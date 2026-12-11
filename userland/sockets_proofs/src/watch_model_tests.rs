// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The watch table against a reference written separately, over long random
//! runs of everything a client and the transports can do to it.
//!
//! The reference is the property a waiter relies on, stated directly: every
//! rise in an asked-for direction after the last time the client was told,
//! or after it last met EAGAIN, reaches the client exactly once, and HUP or
//! ERR reaches it once. Delivery is checked on what the client actually
//! receives (doorbells and ARM replies), never on the insides of the table, and
//! a doorbell may be lost on the way, as the kernel drops one that lands
//! while its thread waits on a call: the client, not knowing, ARMs with a
//! seq that is not the one out, and must still be told everything.

use std::collections::HashMap;

use crate::sockets::SocketKey;
use crate::watch::table::{self, Armed, Ready, ERR, HUP, READ, WRITE};

type Watches = table::Watches<SocketKey, { crate::bounds::TABLE_CAP }>;

/// A small deterministic generator, so a failing seed reproduces.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[derive(Default, Clone)]
struct Expect {
    interest: u8,
    armed: u8,
    owed: u8,
    hup_told: bool,
}

const SOCKETS: u32 = 6;
const WAITERS: [u32; 2] = [500, 501];

fn waiter_of(h: u32) -> u32 {
    WAITERS[(h % 2) as usize]
}

fn token_of(h: u32) -> u64 {
    0xABCD_0000 + u64::from(h)
}

fn run(seed: u64, steps: usize) {
    let mut rng = Rng(seed | 1);
    let mut w = Watches::new();
    let mut model: HashMap<u32, Expect> = HashMap::new();
    // The doorbell out per waiter, and whether the client got it.
    let mut outstanding: HashMap<u32, (u64, bool)> = HashMap::new();
    let mut out = [Ready { token: 0, bits: 0 }; 16];
    let deliver = |model: &mut HashMap<u32, Expect>, got: &[Ready]| {
        for r in got {
            let h = (r.token - 0xABCD_0000) as u32;
            let e = model.get_mut(&h).expect("told about a socket nobody watches");
            assert_eq!(
                r.bits & !e.owed,
                0,
                "seed {seed}: told {:#x}, owed only {:#x}",
                r.bits,
                e.owed
            );
            e.owed &= !r.bits;
        }
    };
    for _ in 0..steps {
        let h = rng.below(u64::from(SOCKETS)) as u32;
        let k = SocketKey { pid: 1, handle: h };
        match rng.below(7) {
            0 => {
                let interest = [READ, WRITE, READ | WRITE][rng.below(3) as usize];
                let level = (rng.below(16)) as u8;
                assert_eq!(w.watch(k, interest, token_of(h), waiter_of(h), level), Ok(level));
                model.insert(
                    h,
                    Expect {
                        interest,
                        armed: interest & !level,
                        owed: 0,
                        hup_told: level & (HUP | ERR) != 0,
                    },
                );
            }
            1 => {
                w.unwatch(k);
                model.remove(&h);
                // A waiter left watching nothing is forgotten, its doorbell
                // with it: its ARM is stale from here on.
                let tid = waiter_of(h);
                if !model.keys().any(|x| waiter_of(*x) == tid) {
                    outstanding.remove(&tid);
                }
            }
            2 => {
                let dir = [READ, WRITE][rng.below(2) as usize];
                w.rearm(k, dir);
                if let Some(e) = model.get_mut(&h) {
                    e.armed |= dir & e.interest;
                }
            }
            3 | 4 => {
                let level = rng.below(16) as u8;
                let due = w.observe(k, level);
                if let Some(e) = model.get_mut(&h) {
                    let mut fire = e.armed & level;
                    if level & (HUP | ERR) != 0 && !e.hup_told {
                        fire |= level & (HUP | ERR);
                        e.hup_told = true;
                    }
                    e.armed &= !fire;
                    e.owed |= fire;
                    let tid = waiter_of(h);
                    assert_eq!(
                        due,
                        (fire != 0 && !outstanding.contains_key(&tid)).then_some(tid),
                        "seed {seed}: doorbell due"
                    );
                } else {
                    assert_eq!(due, None);
                }
            }
            5 => {
                let tid = WAITERS[rng.below(2) as usize];
                let max = 1 + rng.below(4) as usize;
                match w.harvest(tid, max, &mut out) {
                    Some((seq, n, _)) => {
                        assert!(!outstanding.contains_key(&tid), "seed {seed}: two outstanding");
                        let lost = rng.below(4) == 0;
                        outstanding.insert(tid, (seq, !lost));
                        if !lost {
                            deliver(&mut model, &out[..n]);
                        }
                    }
                    None => {
                        let owed = model.iter().any(|(h, e)| waiter_of(*h) == tid && e.owed != 0);
                        assert!(
                            outstanding.contains_key(&tid) || !owed,
                            "seed {seed}: owed but not handed"
                        );
                    }
                }
            }
            _ => {
                let tid = WAITERS[rng.below(2) as usize];
                if let Some((seq, got)) = outstanding.remove(&tid) {
                    // A client that lost its doorbell does not know its seq.
                    let named = if got { seq } else { 0 };
                    let want = if got { Armed::Acked } else { Armed::Resent };
                    assert_eq!(w.arm(tid, named), want, "seed {seed}: arm");
                    let (n, _) = w.take(tid, 16, &mut out);
                    deliver(&mut model, &out[..n]);
                }
            }
        }
    }
    // Drain: everything still owed reaches its waiter.
    for tid in WAITERS {
        if let Some((seq, got)) = outstanding.remove(&tid) {
            let _ = w.arm(tid, if got { seq } else { 0 });
        }
        loop {
            let (n, more) = w.take(tid, 16, &mut out);
            deliver(&mut model, &out[..n]);
            if !more {
                break;
            }
        }
    }
    for (h, e) in &model {
        assert_eq!(e.owed, 0, "seed {seed}: socket {h} still owed {:#x}", e.owed);
    }
}

#[test]
fn every_owed_rise_reaches_its_waiter_exactly_once() {
    for seed in 1..=200u64 {
        run(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15), 400);
    }
}

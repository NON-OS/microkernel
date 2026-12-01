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
//! The hop over long random runs, against the rule stated directly: every
//! rise in an asked-for direction since the level last read, and HUP or
//! ERR once, reaches its waiter exactly once, whether by a doorbell or by
//! an ARM's reply, while doorbells are refused by a full inbox or dropped
//! by a waiter in a call (which then ARMs with seq 0).

use std::collections::HashMap;

use super::doorbell::{ENTRY, HEADER};
use super::doorbell_read::{decode_header, entry};
use super::engine::Hop;
use super::key::Watched;
use super::table::{Ready, ERR, HUP, READ, WRITE};

const CAP: usize = 12;
const WAITERS: [u32; 2] = [300, 301];

fn key(i: u32) -> Watched {
    match i % 3 {
        0 => Watched::Conn { owner: WAITERS[(i % 2) as usize], index: i },
        1 => Watched::Listener { owner: WAITERS[(i % 2) as usize], index: i },
        _ => Watched::Udp { owner: WAITERS[(i % 2) as usize], port: i as u16 },
    }
}

#[derive(Clone, Copy)]
struct Expect {
    interest: u8,
    last: u8,
    hup_told: bool,
    owed: u8,
}

#[test]
fn every_rise_reaches_its_waiter_exactly_once() {
    for seed in 1..=300u64 {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        let mut hop = Hop::<CAP>::new();
        let mut level: HashMap<Watched, u8> = HashMap::new();
        let mut model: HashMap<u32, Expect> = HashMap::new();
        // Per waiter: the doorbell out, and whether the waiter saw it.
        let mut out: HashMap<u32, (u64, bool)> = HashMap::new();
        let mut buf = [0u8; HEADER + CAP * ENTRY];
        let tell = |model: &mut HashMap<u32, Expect>, got: &[Ready]| {
            for r in got {
                let e = model.get_mut(&(r.token as u32)).expect("told of an unwatched key");
                assert_eq!(
                    r.bits & !e.owed,
                    0,
                    "seed {seed}: told {:#x}, owed {:#x}",
                    r.bits,
                    e.owed
                );
                e.owed &= !r.bits;
            }
        };
        let read = |msg: &[u8]| -> (u64, Vec<Ready>) {
            let h = decode_header(msg).unwrap();
            (h.seq, (0..h.count).map(|i| entry(msg, &h, i).unwrap()).collect())
        };
        for _ in 0..600 {
            let i = next(8) as u32;
            let k = key(i);
            let tid = WAITERS[(i % 2) as usize];
            match next(6) {
                0 => {
                    let interest = [READ, WRITE, READ | WRITE][next(3) as usize];
                    let now = next(16) as u8;
                    level.insert(k, now);
                    hop.watch(k, interest, u64::from(i), tid, now).unwrap();
                    model.insert(
                        i,
                        Expect { interest, last: now, hup_told: now & (HUP | ERR) != 0, owed: 0 },
                    );
                }
                1 | 2 => {
                    level.insert(k, next(16) as u8);
                }
                3 => {
                    // A sweep: the model fires every watched key's rises.
                    for (j, e) in model.iter_mut() {
                        let now = *level.get(&key(*j)).unwrap_or(&0);
                        let mut fire = !e.last & now & e.interest;
                        if now & (HUP | ERR) != 0 && !e.hup_told {
                            fire |= now & (HUP | ERR);
                            e.hup_told = true;
                        }
                        e.last = now;
                        e.owed |= fire;
                    }
                    let refuse = next(5) == 0;
                    let mut rung = Vec::new();
                    hop.sweep(
                        |k| *level.get(&k).unwrap_or(&0),
                        4476,
                        &mut buf,
                        |t, msg| {
                            if refuse {
                                return false;
                            }
                            rung.push((t, read(msg)));
                            true
                        },
                    );
                    for (t, (seq, got)) in rung {
                        assert!(
                            !out.contains_key(&t),
                            "seed {seed}: a second doorbell out for {t}"
                        );
                        let seen = next(4) != 0;
                        out.insert(t, (seq, seen));
                        if seen {
                            tell(&mut model, &got);
                        }
                    }
                }
                4 => {
                    if let Some((seq, seen)) = out.remove(&tid) {
                        let n = hop.arm(tid, if seen { seq } else { 0 }, 4476, &mut buf);
                        let (zero, got) = read(&buf[..n]);
                        assert_eq!(zero, 0);
                        tell(&mut model, &got);
                    }
                }
                _ => {
                    hop.unwatch(k);
                    model.remove(&i);
                    level.remove(&k);
                    if !model.keys().any(|j| WAITERS[(j % 2) as usize] == tid) {
                        out.remove(&tid);
                    }
                }
            }
        }
        // Drain: every waiter ARMs whatever it holds, then once more.
        for tid in WAITERS {
            let seq = out.remove(&tid).map(|(s, seen)| if seen { s } else { 0 }).unwrap_or(0);
            let n = hop.arm(tid, seq, 4476, &mut buf);
            tell(&mut model, &read(&buf[..n]).1);
        }
        for (j, e) in &model {
            assert_eq!(e.owed, 0, "seed {seed}: key {j} still owed {:#x}", e.owed);
        }
    }
}

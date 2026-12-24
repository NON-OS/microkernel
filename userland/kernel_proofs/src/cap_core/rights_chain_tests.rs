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

//! Rights only narrow, over random chains of derivations (core::step and
//! core::rendezvous): three processes copy, mint, move, delete and revoke
//! capabilities, carry them to each other over an endpoint and make new
//! objects, asking for rights at random, as often wider than the source as
//! narrower. After every step of 500 seeds of 300: no capability holds a
//! right its parent lacks, and it names the object and kind its parent
//! does; a capability never gains a right while it stays in its slot; a
//! copy or a mint that ran holds exactly the rights asked, which its source
//! held, and one that asked for more was refused as RightsGrow; a carried
//! capability holds the rights of the one it was carried from; and the
//! state is whole.

use std::collections::HashMap;

use super::core_rule::ipc::{Msg, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{give_up, receive, send, Now};
use super::core_rule::{Call, Cap, CapError, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const PROCS: u32 = 3;
const SLOTS: usize = 10;
const EP: u32 = 1;
/// Every right a capability can hold, and one beyond them, asked for too.
const ALL: u16 = 0b1111;

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn key(p: u32) -> usize {
    0x7000 + p as usize
}

fn thread(p: u32) -> u32 {
    100 * p
}

/// Each process with a thread of its own, and one endpoint all three hold
/// with every right, the root in process 1.
fn world() -> Held {
    let mut h = Held::new(0, 0);
    for p in 1..=PROCS {
        open(&mut h, p, key(p), 1 << CLASS_IPC, SLOTS);
        join(&mut h, p, key(p), thread(p));
    }
    make(&mut h, 1, key(1), KIND_ENDPOINT, EP).unwrap();
    let mut ep = h.tables[1].slots[EP as usize].unwrap();
    ep.parent = Some(SlotRef { pid: 1, handle: EP });
    for p in 2..=PROCS {
        h.tables[p as usize].slots[EP as usize] = Some(ep);
    }
    super::core_rule::links::rebuild(&mut h.tables);
    h
}

/// Who holds what: by process and slot, the capability there, each one
/// told apart by when it was born.
fn holdings(h: &Held) -> HashMap<(u32, u32, u64), Cap> {
    let mut out = HashMap::new();
    for p in 1..=PROCS {
        for (s, k) in h.tables[p as usize].slots.iter().enumerate() {
            if let Some(k) = k {
                out.insert((p, s as u32, k.born), *k);
            }
        }
    }
    out
}

/// Every capability against its parent, and against what it held before.
fn narrowed(h: &Held, before: &HashMap<(u32, u32, u64), Cap>) -> Vec<String> {
    let mut out = Vec::new();
    for ((p, s, born), k) in holdings(h) {
        if let Some(parent) = k.parent {
            match h.tables[parent.pid as usize].slots.get(parent.handle as usize).copied().flatten()
            {
                Some(up) if k.rights & !up.rights != 0 => out.push(format!(
                    "{p}:{s} holds {:#b}, its parent {}:{} only {:#b}",
                    k.rights, parent.pid, parent.handle, up.rights
                )),
                Some(up) if (up.object, up.kind) != (k.object, k.kind) => {
                    out.push(format!("{p}:{s} names another object than its parent"))
                }
                Some(_) => {}
                None => out.push(format!("{p}:{s} has a parent at an empty slot")),
            }
        }
        if let Some(was) = before.get(&(p, s, born)) {
            if k.rights & !was.rights != 0 {
                out.push(format!("{p}:{s} gained rights: {:#b} to {:#b}", was.rights, k.rights));
            }
        }
    }
    out
}

/// How often each kind of derivation ran or was refused for asking more.
#[derive(Default)]
struct Seen {
    derived: usize,
    grow: usize,
    carried: usize,
}

/// One random step. A copy or a mint is checked against what it asked; a
/// carried capability against the one it was carried from.
fn step(h: &mut Held, r: &mut Rng, out: &mut Vec<String>, seen: &mut Seen) {
    let p = 1 + r.next(PROCS as usize) as u32;
    let slot = |r: &mut Rng| 1 + r.next(SLOTS - 1) as u32;
    let (src, dst, rights) = (slot(r), slot(r), r.next(ALL as usize + 1) as u16);
    let had = h.tables[p as usize].slots[src as usize];
    match r.next(8) {
        0 | 1 => {
            let call = if r.next(2) == 0 {
                Call::Copy { src, dst, rights }
            } else {
                Call::Mint { src, dst, rights, badge: 1 + r.next(9) as u64 }
            };
            match run(h, p, key(p), call) {
                Ok(()) => {
                    seen.derived += 1;
                    let got = h.tables[p as usize].slots[dst as usize].unwrap();
                    let from = had.map_or(0, |k| k.rights);
                    if got.rights != rights || rights & !from != 0 {
                        out.push(format!("{call:?} from {from:#b} gave {:#b}", got.rights));
                    }
                }
                Err(e) => {
                    let wider = had.is_some_and(|k| rights & !k.rights != 0);
                    let grow = e == super::core_rule::waits::Refused::Cap(CapError::RightsGrow);
                    seen.grow += usize::from(grow);
                    if grow && !wider {
                        out.push(format!("{call:?} refused as RightsGrow, asking no more"));
                    }
                }
            }
        }
        2 => {
            let _ = run(h, p, key(p), Call::Move { src, dst });
        }
        3 => {
            let _ = run(h, p, key(p), Call::Delete { slot: src });
        }
        4 => {
            let _ = run(h, p, key(p), Call::Revoke { slot: src });
        }
        5 => {
            let kind = [KIND_ENDPOINT, KIND_NOTIFICATION][r.next(2)];
            let _ = make(h, p, key(p), kind, dst);
        }
        _ => {
            // Carry the capability at `src` of p to q, landing at `dst`.
            let q = 1 + r.next(PROCS as usize) as u32;
            if q == p {
                return;
            }
            let waiting =
                receive(h, q, key(q), thread(q), EP, dst).is_ok_and(|w| w.now == Now::Wait);
            let sent = send(h, p, key(p), thread(p), EP, Msg::EMPTY, false, src);
            if let (true, Ok(_), Some(k)) = (waiting, &sent, had) {
                match h.tables[q as usize].slots[dst as usize] {
                    Some(got) if got.rights != k.rights => out.push(format!(
                        "{p}:{src} carried with {:#b} landed with {:#b}",
                        k.rights, got.rights
                    )),
                    Some(_) => seen.carried += 1,
                    None => out.push(format!("{p}:{src} carried and landed nowhere")),
                }
            }
            if waiting {
                give_up(h, q, key(q), thread(q));
            }
        }
    }
}

#[test]
fn a_derived_capability_never_holds_a_right_its_source_lacks() {
    let (mut seen, mut grown) = (Seen::default(), 0);
    for seed in 1..=500u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut h = world();
        for n in 0..300 {
            let before = holdings(&h);
            let mut out = Vec::new();
            step(&mut h, &mut r, &mut out, &mut seen);
            out.extend(narrowed(&h, &before));
            out.extend(super::invariants::broken(&h));
            assert!(out.is_empty(), "seed {seed}, step {n}: {out:?}");
        }
        let every = RIGHT_SEND | RIGHT_RECV | RIGHT_GRANT;
        grown += holdings(&h).values().filter(|k| k.rights & !every != 0).count();
    }
    assert_eq!(grown, 0, "a capability holds a right no object has");
    assert!(seen.derived >= 2_000, "only {} copies and mints ran", seen.derived);
    assert!(seen.grow >= 3_000, "only {} asked for more and were refused", seen.grow);
    assert!(seen.carried >= 500, "only {} capabilities carried", seen.carried);
}

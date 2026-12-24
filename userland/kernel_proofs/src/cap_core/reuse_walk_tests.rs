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

//! An object id is never handed out twice, and no handle ever names an
//! index after it was freed (core::make, core::step, core::life::close
//! and the sweep a make runs once its quota is spent, as the kernel calls
//! them). Three processes take 100,000 random steps: make an endpoint or
//! a notification, copy one within a table, hand one to another process,
//! delete, revoke, or now and then end and open again on the same pid.
//! A make sweeps each time its maker's quota of 64 is spent, so indices
//! come back again and again; an end forgets the quota, so ends are rare. After every step each handle in every table names an object
//! in use whose id, generation and index, is the one the handle holds; no
//! make returns an id any make returned before; and once every process
//! has ended, a sweep leaves no object in use.

use std::collections::HashSet;

use super::core_rule::ipc::OBJ_INDEX_BITS;
use super::core_rule::life::{close, open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::sweep::sweep;
use super::core_rule::{Call, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const STEPS: usize = 100_000;
const PIDS: u32 = 3;
const SLOTS: u32 = 24;

struct Walk {
    h: Held,
    keys: [usize; PIDS as usize + 1],
    issued: HashSet<u64>,
    seen_index: HashSet<usize>,
    reused: usize,
    rng: u64,
}

impl Walk {
    fn next(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }
    fn pick(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pid(&mut self) -> u32 {
        1 + self.pick(PIDS as u64) as u32
    }
    fn slot(&mut self) -> u32 {
        1 + self.pick(SLOTS as u64 - 1) as u32
    }
    fn key(&self, p: u32) -> usize {
        self.keys[p as usize]
    }
}

fn walk() -> Walk {
    let mut w = Walk {
        h: Held::new(0, 0),
        keys: [0; PIDS as usize + 1],
        issued: HashSet::new(),
        seen_index: HashSet::new(),
        reused: 0,
        rng: 0x2545_F491_4F6C_DD1D,
    };
    for p in 1..=PIDS {
        w.keys[p as usize] = 0x100 * p as usize;
        open(&mut w.h, p, w.keys[p as usize], 1 << CLASS_IPC, SLOTS as usize);
    }
    w
}

/// One random step.
fn step(w: &mut Walk, n: usize) {
    let (p, s) = (w.pid(), w.slot());
    let k = w.key(p);
    if w.pick(1024) == 0 {
        // The process ends; a new one opens on its pid.
        close(&mut w.h, p, k);
        w.keys[p as usize] = k + 1;
        open(&mut w.h, p, k + 1, 1 << CLASS_IPC, SLOTS as usize);
        return;
    }
    match w.pick(15) {
        0..=5 => {
            let kind = if w.pick(2) == 0 { KIND_ENDPOINT } else { KIND_NOTIFICATION };
            if let Ok(id) = make(&mut w.h, p, k, kind, s) {
                assert!(w.issued.insert(id), "step {n}: id {id:#x} handed out a second time");
                let i = (id & ((1 << OBJ_INDEX_BITS) - 1)) as usize;
                if !w.seen_index.insert(i) {
                    w.reused += 1;
                }
            }
        }
        6..=7 => {
            let d = w.slot();
            let _ = run(&mut w.h, p, k, Call::Copy { src: s, dst: d, rights: 0 });
        }
        8..=9 => {
            // Hand the capability at `s` to another process, derived from
            // it, as a transfer lands one.
            let to = w.pid();
            let d = w.slot();
            let from = w.h.tables[p as usize].slots[s as usize];
            if let Some(mut cap) = from {
                if to != p && w.h.tables[to as usize].slots[d as usize].is_none() {
                    cap.parent = Some(SlotRef { pid: p, handle: s });
                    w.h.tables[to as usize].slots[d as usize] = Some(cap);
                    super::core_rule::links::rebuild(&mut w.h.tables);
                }
            }
        }
        10..=12 => {
            let _ = run(&mut w.h, p, k, Call::Delete { slot: s });
        }
        _ => {
            let _ = run(&mut w.h, p, k, Call::Revoke { slot: s });
        }
    }
}

/// Each handle names an object in use with the id it holds.
fn handles_name_live_objects(h: &Held, n: usize) {
    for (p, t) in h.tables.iter().enumerate() {
        for (s, k) in t.slots.iter().enumerate() {
            let Some(k) = k else { continue };
            let i = (k.object & ((1 << OBJ_INDEX_BITS) - 1)) as usize;
            assert!(h.objects.in_use(i), "step {n}: {p}:{s} names index {i}, which was freed");
            let id = (h.objects.gen[i] << OBJ_INDEX_BITS) | i as u64;
            assert_eq!(
                id, k.object,
                "step {n}: {p}:{s} names {:#x}, the index now holds {id:#x}",
                k.object
            );
        }
    }
}

#[test]
fn a_freed_id_is_never_named_again_nor_handed_out_twice() {
    let mut w = walk();
    for n in 0..STEPS {
        step(&mut w, n);
        handles_name_live_objects(&w.h, n);
        if n % 10_000 == 0 {
            let bad = super::invariants::broken(&w.h);
            assert!(bad.is_empty(), "step {n}: {bad:?}");
        }
    }
    assert!(w.reused > 1_000, "indices came back only {} times", w.reused);
    for p in 1..=PIDS {
        let k = w.key(p);
        close(&mut w.h, p, k);
    }
    let h = &mut w.h;
    sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
    let left = h.objects.used.iter().filter(|&&u| u).count();
    assert_eq!(left, 0, "{left} objects in use once every process ended");
}

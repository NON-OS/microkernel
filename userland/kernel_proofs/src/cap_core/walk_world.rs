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

//! The world of the random walk: three processes of three threads, each
//! holding one shared endpoint and one shared notification, reopened
//! afresh under a new key when the walk ends one.

use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::{Cap, KIND_ENDPOINT, KIND_NOTIFICATION};

/// A source of choices: a number below `n`.
pub trait Pick {
    fn next(&mut self, n: usize) -> usize;
}

pub(super) const PROCS: u32 = 3;
pub(super) const SLOTS: usize = 8;

/// Process `p` (1..=PROCS), its key for generation `gen`, its threads.
pub struct World {
    pub h: Held,
    pub(super) gen: [usize; PROCS as usize + 1],
    pub(super) shared: [u64; 2],
}

pub(super) fn key(w: &World, p: u32) -> usize {
    0x1000 * p as usize + w.gen[p as usize]
}

pub(super) fn threads(p: u32) -> [u32; 3] {
    [p, 10 * p + 1, 10 * p + 2]
}

/// Open process `p` afresh, its threads joined, holding the shared endpoint
/// (all rights) at slot 1 and the shared notification at slot 2.
pub(super) fn start(w: &mut World, p: u32) {
    w.gen[p as usize] += 1;
    let k = key(w, p);
    open(&mut w.h, p, k, 1 << CLASS_IPC, SLOTS);
    for t in &threads(p)[1..] {
        join(&mut w.h, p, k, *t);
    }
    for (slot, (kind, rights)) in
        [(KIND_ENDPOINT, 7), (KIND_NOTIFICATION, 3)].into_iter().enumerate()
    {
        if w.h.objects.in_use(super::core_rule::ipc::ix(w.shared[slot])) {
            let cap = Cap {
                object: w.shared[slot],
                kind,
                class: CLASS_IPC,
                rights,
                badge: p as u64,
                parent: None,
                born: 0,
            };
            w.h.tables[p as usize].slots[slot + 1] = Some(cap);
        }
    }
}

pub fn world() -> World {
    let mut w = World { h: Held::new(0, 0), gen: [0; PROCS as usize + 1], shared: [0; 2] };
    w.gen[1] = 1;
    let k = key(&w, 1);
    open(&mut w.h, 1, k, 1 << CLASS_IPC, SLOTS);
    w.shared[0] = make(&mut w.h, 1, k, KIND_ENDPOINT, 1).unwrap();
    w.shared[1] = make(&mut w.h, 1, k, KIND_NOTIFICATION, 2).unwrap();
    w.h.tables[1].slots[1] = None;
    w.h.tables[1].slots[2] = None;
    w.gen[1] = 0;
    for p in 1..=PROCS {
        start(&mut w, p);
    }
    w
}

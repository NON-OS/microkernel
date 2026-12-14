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

//! The sweep (core::sweep) with core::make: an id is never given twice,
//! even when its index is used again; a sweep keeps every object a
//! capability names or a thread waits on; and the objects in use stay
//! bounded by the capabilities that name them.

use super::core_rule::ipc::{ix, send, Msg, Sent};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, MakeError, CLASS_IPC};
use super::core_rule::objects::OBJECTS;
use super::core_rule::sweep::sweep;
use super::core_rule::{Cap, KIND_ENDPOINT, KIND_NOTIFICATION};

const A: u32 = 1;
const KEY: usize = 0xA000;
const IPC_MASK: u64 = 1 << CLASS_IPC;

fn held(mask: u64) -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KEY, mask, 8);
    h
}

#[test]
fn an_index_used_again_names_a_new_object() {
    let mut h = held(IPC_MASK);
    let first = make(&mut h, A, KEY, KIND_ENDPOINT, 1).unwrap();
    h.tables[A as usize].slots[1] = None;
    assert_eq!(
        sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota),
        1
    );
    let second = make(&mut h, A, KEY, KIND_NOTIFICATION, 1).unwrap();
    assert_eq!(ix(second), ix(first));
    assert_ne!(second, first, "a fresh id");
}

#[test]
fn a_sweep_keeps_every_named_or_waited_object() {
    let mut h = held(IPC_MASK);
    let named = make(&mut h, A, KEY, KIND_NOTIFICATION, 1).unwrap();
    let waited = make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    assert_eq!(
        send(&h.tables, &mut h.ipc, &mut h.clock, A, 2, Msg::EMPTY, false),
        Ok(Sent::Blocked)
    );
    h.tables[A as usize].slots[2] = None;
    h.notes.word[ix(named)] = 5;
    assert_eq!(
        sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota),
        0
    );
    assert!(h.objects.in_use(ix(named)) && h.objects.in_use(ix(waited)));
    assert_eq!(h.notes.word[ix(named)], 5);
}

#[test]
fn every_index_named_leaves_nothing_to_make() {
    let mut h = Held::new(OBJECTS, 0);
    let per = 4095;
    let mut pid = 1;
    let mut o = 0;
    while o < OBJECTS {
        open(&mut h, pid, KEY + pid as usize, IPC_MASK, 4096);
        for s in 1..=per {
            if o < OBJECTS {
                h.tables[pid as usize].slots[s] = Some(Cap {
                    object: o as u64,
                    kind: KIND_ENDPOINT,
                    class: CLASS_IPC,
                    rights: 7,
                    badge: 0,
                    parent: None,
                    born: 0,
                });
                o += 1;
            }
        }
        pid += 1;
    }
    open(&mut h, pid, KEY, IPC_MASK, 4);
    assert_eq!(make(&mut h, pid, KEY, KIND_ENDPOINT, 1), Err(MakeError::Full));
    assert!(h.tables[pid as usize].slots[1].is_none());
    h.tables[1].slots[7] = None;
    let id = make(&mut h, pid, KEY, KIND_ENDPOINT, 1).unwrap();
    assert_eq!(ix(id), 6, "the one index no capability names");
}

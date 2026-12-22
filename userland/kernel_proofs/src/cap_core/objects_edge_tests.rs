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

//! The object pool and the sweep at their bounds (core::objects,
//! core::sweep): an index whose generation reaches the last is retired
//! and never handed out again, an index past the end is neither in use nor
//! freed, and a sweep frees objects that have no queue, word or waiter
//! list, as a MemoryObject has none.

use super::core_rule::ipc::{Ipc, Notes, OBJ_INDEX_BITS};
use super::core_rule::objects::Objects;
use super::core_rule::quota::Quota;
use super::core_rule::sweep::sweep;
use super::core_rule::Table;

/// The last generation an index is given out at, as core::objects sets it.
const LAST_GEN: u64 = (1 << (64 - OBJ_INDEX_BITS)) - 1;
const INDEX: u64 = (1 << OBJ_INDEX_BITS) - 1;

#[test]
fn an_index_at_its_last_generation_is_retired() {
    let mut o = Objects::new(0);
    let id = o.take(3).unwrap();
    let i = (id & INDEX) as usize;
    o.gen[i] = LAST_GEN - 1;
    o.give_back(id);
    assert_eq!((o.gen[i], o.free.clone()), (LAST_GEN, vec![i as u32]));
    let last = o.take(3).unwrap();
    assert_eq!(last >> OBJ_INDEX_BITS, LAST_GEN);
    o.give_back(last);
    assert!(o.free.is_empty(), "retired, never handed out again");
    assert!(!o.in_use(i));
    assert_ne!(o.take(3).unwrap() & INDEX, i as u64, "a new index instead");
}

#[test]
fn an_index_past_the_end_is_neither_in_use_nor_freed() {
    let mut o = Objects::new(2);
    assert!(o.in_use(1) && !o.in_use(2));
    o.give_back(5);
    assert_eq!((o.used.len(), o.free.len()), (2, 0));
}

#[test]
fn a_sweep_frees_objects_that_have_no_queue_word_or_waiters() {
    let mut o = Objects::new(3);
    let tables: Vec<Table> = Vec::new();
    let (mut ipc, mut notes, mut quota) = (Ipc::new(0, 0), Notes::new(0), Quota::new());
    assert_eq!(sweep(&mut o, &tables, &mut ipc, &mut notes, &[], &mut quota), 3);
    assert_eq!(o.free.len(), 3);
}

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
//! Free the object indices nothing refers to: no capability in any table
//! names them, their endpoint queue is empty and no thread waits on them.
//! `core::make` runs it when every index is in use or the quota is spent.
//! Indexed loops, which the extraction translates as the machine runs them.

use alloc::vec::Vec;

use super::ipc::{ix, Ipc, Notes, Queue};
use super::objects::Objects;
use super::quota::Quota;
use super::types::Table;

/// Free every index in use that no capability in `tables` names, whose
/// endpoint queue is empty and on which no thread is listed as waiting
/// (`waiting`, by index), clearing its queue and notification word: a
/// waiter left listed on a freed index would be woken by the next object
/// to take it. Returns how many were freed; one pass over every slot.
pub fn sweep(
    objs: &mut Objects,
    tables: &[Table],
    ipc: &mut Ipc,
    notes: &mut Notes,
    waiting: &[Vec<u32>],
    quota: &mut Quota,
) -> usize {
    let named = named_objects(objs.used.len(), tables);
    let mut freed = 0;
    let mut i = 0;
    while i < named.len() {
        let waited = ipc.queues.get(i).is_some_and(|q| q.head.is_some())
            || waiting.get(i).is_some_and(|w| !w.is_empty());
        if objs.used[i] && !named[i] && !waited {
            objs.release(i);
            quota.release(i);
            if let Some(q) = ipc.queues.get_mut(i) {
                *q = Queue { head: None, tail: None };
            }
            if let Some(w) = notes.word.get_mut(i) {
                *w = 0;
            }
            freed += 1;
        }
        i += 1;
    }
    freed
}

/// For each of the first `n` indices, whether a capability in `tables`
/// names the object there.
fn named_objects(n: usize, tables: &[Table]) -> Vec<bool> {
    let mut named = alloc::vec![false; n];
    let mut t = 0;
    while t < tables.len() {
        let mut s = 0;
        while s < tables[t].slots.len() {
            if let Some(k) = &tables[t].slots[s] {
                let i = ix(k.object);
                if i < n {
                    named[i] = true;
                }
            }
            s += 1;
        }
        t += 1;
    }
    named
}

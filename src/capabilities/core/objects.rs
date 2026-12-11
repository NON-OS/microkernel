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
//! The objects the kernel has made, by index: which indices are in use, the
//! kind at each, and the generation that keeps every id fresh. An id is the
//! generation above the index (`ipc::ix` reads the index back), so an
//! index used again names a new object, as `Formal.Cap` asks of creation
//! (`created o = none`). When every index is in use, a sweep frees each
//! one that no capability in any table names and no thread waits on.
//! Endpoint queues and notification words are indexed the same way.

use alloc::vec::Vec;

use super::ipc::{ix, Ipc, Notes, Queue, OBJ_INDEX_BITS};
use super::quota::Quota;
use super::types::Table;

/// Objects in use at once: 65,536.
pub const OBJECTS: usize = 1 << OBJ_INDEX_BITS;

/// A generation past this is not given out: its index is retired.
const LAST_GEN: u64 = (1 << (64 - OBJ_INDEX_BITS)) - 1;

pub struct Objects {
    pub gen: Vec<u64>,
    pub kind: Vec<u8>,
    pub used: Vec<bool>,
    pub free: Vec<u32>,
}

impl Objects {
    /// No object made. Indices below `preset` are in use: objects the
    /// holder set up itself, freed by a sweep like any other.
    pub fn new(preset: usize) -> Objects {
        let n = if preset > OBJECTS { OBJECTS } else { preset };
        Objects { gen: alloc::vec![0; n], kind: alloc::vec![0; n], used: alloc::vec![true; n], free: Vec::new() }
    }

    /// The id of a new object of `kind`, or None when every index is in use.
    pub fn take(&mut self, kind: u8) -> Option<u64> {
        let i = match self.free.pop() {
            Some(i) => i as usize,
            None if self.used.len() < OBJECTS => {
                self.gen.push(0);
                self.kind.push(0);
                self.used.push(false);
                self.used.len() - 1
            }
            None => return None,
        };
        self.used[i] = true;
        self.kind[i] = kind;
        Some((self.gen[i] << OBJ_INDEX_BITS) | i as u64)
    }

    /// Free the index of `id`, taken and never handed out.
    pub fn give_back(&mut self, id: u64) {
        self.release(ix(id));
    }

    fn release(&mut self, i: usize) {
        if i >= self.used.len() || !self.used[i] {
            return;
        }
        self.used[i] = false;
        if self.gen[i] < LAST_GEN {
            self.gen[i] += 1;
            self.free.push(i as u32);
        }
    }

    /// Whether the object at index `i` is in use.
    pub fn in_use(&self, i: usize) -> bool {
        i < self.used.len() && self.used[i]
    }
}

/// Free every index in use that no capability in `tables` names, whose
/// endpoint queue is empty and on which no thread is listed as waiting
/// (`waiting`, by index), clearing its queue and notification word: a
/// waiter left listed on a freed index would be woken by the next object
/// to take it. Returns how many were freed; one pass over every slot.
pub fn sweep(objs: &mut Objects, tables: &[Table], ipc: &mut Ipc, notes: &mut Notes, waiting: &[Vec<u32>], quota: &mut Quota) -> usize {
    let mut named = alloc::vec![false; objs.used.len()];
    for t in tables {
        for k in t.slots.iter().flatten() {
            if let Some(n) = named.get_mut(ix(k.object)) {
                *n = true;
            }
        }
    }
    let mut freed = 0;
    for (i, &n) in named.iter().enumerate() {
        let waited = ipc.queues.get(i).is_some_and(|q| q.head.is_some())
            || waiting.get(i).is_some_and(|w| !w.is_empty());
        if objs.used[i] && !n && !waited {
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
    }
    freed
}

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

//! Checked chunks kept by number, the least recently used dropped first,
//! within a budget in bytes. Only a chunk that passed its digest is ever
//! put here.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

pub struct Cache {
    budget: usize,
    held: usize,
    tick: u64,
    chunks: BTreeMap<u64, (u64, Vec<u8>)>,
}

impl Cache {
    pub fn new(budget: usize) -> Self {
        Cache { budget, held: 0, tick: 0, chunks: BTreeMap::new() }
    }

    pub fn get(&mut self, c: u64) -> Option<&[u8]> {
        self.tick += 1;
        let tick = self.tick;
        self.chunks.get_mut(&c).map(|(t, b)| {
            *t = tick;
            &b[..]
        })
    }

    /// Keeps `bytes`, already checked, dropping the least recently used
    /// until it fits; one larger than the whole budget is not kept.
    pub fn put(&mut self, c: u64, bytes: Vec<u8>) {
        if bytes.len() > self.budget {
            return;
        }
        while self.held + bytes.len() > self.budget {
            let Some(old) = self.chunks.iter().min_by_key(|(_, (t, _))| *t).map(|(k, _)| *k) else { break };
            if let Some((_, b)) = self.chunks.remove(&old) {
                self.held -= b.len();
            }
        }
        self.tick += 1;
        self.held += bytes.len();
        if let Some((_, b)) = self.chunks.insert(c, (self.tick, bytes)) {
            self.held -= b.len();
        }
    }

    pub fn held(&self) -> usize {
        self.held
    }
}

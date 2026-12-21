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

//! The chunks the kernel holds after their check (adr/0024), pure, so
//! `kernel_proofs` holds it. At most `SLOTS` chunks, 1 MiB, one read of the
//! most `MkToolchainRead` serves. The eviction is first in, first out: a
//! full cache drops the chunk put longest ago to hold a new one. Only
//! `Shelf::settle` puts a chunk, after its check; a refused bundle loses
//! every chunk it had.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// The chunks held at most.
pub(crate) const SLOTS: usize = 16;

struct Slot {
    bundle: usize,
    chunk: u64,
    bytes: Vec<u8>,
}

/// Checked chunks, by bundle index and chunk number, oldest first.
pub(crate) struct Cache {
    slots: VecDeque<Slot>,
}

impl Cache {
    pub(crate) const fn new() -> Self {
        Cache { slots: VecDeque::new() }
    }

    /// The bytes of chunk `chunk` of bundle `bundle`, when held.
    pub(crate) fn get(&self, bundle: usize, chunk: u64) -> Option<&[u8]> {
        let slot = self.slots.iter().find(|s| s.bundle == bundle && s.chunk == chunk)?;
        Some(&slot.bytes)
    }

    /// Holds a chunk its caller checked, as the newest, and answers the
    /// bytes held: the same buffer, moved, not copied.
    pub(super) fn put(&mut self, bundle: usize, chunk: u64, bytes: Vec<u8>) -> &[u8] {
        self.slots.retain(|s| s.bundle != bundle || s.chunk != chunk);
        while self.slots.len() >= SLOTS {
            self.slots.pop_front();
        }
        self.slots.push_back(Slot { bundle, chunk, bytes });
        self.slots.back().map_or(&[], |s| &s.bytes)
    }

    /// Whether any chunk of `bundle` is held, for the proofs.
    #[cfg(test)]
    pub(crate) fn holds(&self, bundle: usize) -> bool {
        self.slots.iter().any(|s| s.bundle == bundle)
    }

    /// Forgets every chunk of `bundle`.
    pub(crate) fn forget(&mut self, bundle: usize) {
        self.slots.retain(|s| s.bundle != bundle);
    }
}

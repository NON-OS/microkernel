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

//! The virtual ranges of the MMIO window (NKA-2026-089). The window was handed
//! out by a cursor that only went up, and an unmapped range never came back,
//! so the window held 131072 mappings over the life of a boot, not at once:
//! the claim path one-page reads ran it out and every later device map
//! failed. A range unmapped is now given back, kept with its neighbours, and
//! taken again first-fit. Pure, so kernel_proofs holds it.

extern crate alloc;

use alloc::vec::Vec;

pub(crate) struct VaRanges {
    end: u64,
    /// Every address at and above it is free.
    next: u64,
    /// Free ranges below `next`, by base, none touching another.
    free: Vec<(u64, u64)>,
}

impl VaRanges {
    pub(crate) const fn new(base: u64, end: u64) -> Self {
        Self { end, next: base, free: Vec::new() }
    }

    /// `size` bytes (a whole number of pages, more than none), or None.
    pub(crate) fn take(&mut self, size: u64) -> Option<u64> {
        if size == 0 {
            return None;
        }
        if let Some(i) = self.free.iter().position(|&(_, len)| len >= size) {
            let (at, len) = self.free[i];
            if len == size {
                self.free.remove(i);
            } else {
                self.free[i] = (at + size, len - size);
            }
            return Some(at);
        }
        let at = self.next;
        let after = at.checked_add(size).filter(|&e| e <= self.end)?;
        self.next = after;
        Some(at)
    }

    /// Give back `size` bytes at `at`, as `take` handed them out.
    pub(crate) fn give(&mut self, at: u64, size: u64) {
        let pos = self.free.partition_point(|&(b, _)| b < at);
        self.free.insert(pos, (at, size));
        if pos + 1 < self.free.len() && at + size == self.free[pos + 1].0 {
            self.free[pos].1 += self.free[pos + 1].1;
            self.free.remove(pos + 1);
        }
        if pos > 0 && self.free[pos - 1].0 + self.free[pos - 1].1 == at {
            self.free[pos - 1].1 += self.free[pos].1;
            self.free.remove(pos);
        }
        if let Some(&(b, len)) = self.free.last() {
            if b + len == self.next {
                self.next = b;
                self.free.pop();
            }
        }
    }
}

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


//! Giving ranges back, whole or in part.

use super::alloc::vec::Vec;
use super::types::{MmapVa, Range, PAGE_SIZE};

impl MmapVa {
    /// Give back `[base, base + pages * 4 KiB)`: a whole range handed out
    /// (a guarded one with its guards), or any part of plain ranges handed
    /// out, which keep what lies outside it. False, with nothing given back,
    /// for pages not all handed out, or for part of a guarded range.
    ///
    /// Only a whole range used to come back, so a munmap of part of one
    /// left all of it held. The C library makes a PROT_NONE stretch
    /// writable (musl thread stacks) by unmapping part of it and mapping
    /// that part again at its address, and the second step was refused.
    pub fn release(&mut self, base: u64, pages: u64) -> bool {
        if pages == 0 {
            return false;
        }
        if !self.drop_allocated(base, pages) {
            return self.release_part(base, pages);
        }
        let (base, pages) = match self.guarded.binary_search(&base) {
            Ok(at) => {
                self.guarded.remove(at);
                (base - PAGE_SIZE, pages + 2)
            }
            Err(_) => (base, pages),
        };
        self.give_back(base, pages);
        true
    }

    /// `release` of pages that are part of one or more plain ranges handed
    /// out end to end: each keeps its pages outside the stretch.
    pub(super) fn release_part(&mut self, base: u64, pages: u64) -> bool {
        let Some(end) = pages.checked_mul(PAGE_SIZE).and_then(|b| base.checked_add(b)) else {
            return false;
        };
        if !base.is_multiple_of(PAGE_SIZE) {
            return false;
        }
        let hit: Vec<usize> = (0..self.allocated.len())
            .filter(|&i| {
                let r = self.allocated[i];
                base < r.base + r.pages * PAGE_SIZE && r.base < end
            })
            .collect();
        // Every page in the stretch is handed out, by plain ranges only.
        let mut covered = base;
        for &i in &hit {
            let r = self.allocated[i];
            if self.guarded.binary_search(&r.base).is_ok() || r.base > covered {
                return false;
            }
            covered = covered.max(r.base + r.pages * PAGE_SIZE);
        }
        if hit.is_empty() || covered < end {
            return false;
        }
        let taken: Vec<Range> = hit.iter().rev().map(|&i| self.allocated.remove(i)).collect();
        for r in taken {
            let r_end = r.base + r.pages * PAGE_SIZE;
            if r.base < base {
                self.record_allocated(r.base, (base - r.base) / PAGE_SIZE);
            }
            if end < r_end {
                self.record_allocated(end, (r_end - end) / PAGE_SIZE);
            }
        }
        self.give_back(base, pages);
        true
    }

    /// Pages no longer handed out back to the cursor or the free list.
    pub(super) fn give_back(&mut self, base: u64, pages: u64) {
        if base + pages * PAGE_SIZE == self.bump {
            self.bump = base;
            self.absorb_tail();
        } else {
            self.insert_free(base, pages);
        }
    }
}

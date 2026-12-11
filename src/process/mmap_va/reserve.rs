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


//! Taking ranges: fresh, guarded, or at the address of a caller.

use super::types::{MmapVa, Range, PAGE_SIZE, USER_MMAP_BASE, USER_MMAP_END};

impl MmapVa {
    pub fn reserve(&mut self, pages: u64) -> Option<u64> {
        if pages == 0 {
            return None;
        }
        let bytes = pages.checked_mul(PAGE_SIZE)?;
        let base = self.take_from_free(pages, bytes).or_else(|| self.take_from_bump(bytes))?;
        self.record_allocated(base, pages);
        Some(base)
    }

    /// `pages` pages with an unmapped guard page on each side. The base
    /// returned is the first usable page; `release` with the same base and
    /// count gives back the guards with it.
    pub fn reserve_guarded(&mut self, pages: u64) -> Option<u64> {
        if pages == 0 {
            return None;
        }
        let outer = pages.checked_add(2)?;
        let bytes = outer.checked_mul(PAGE_SIZE)?;
        let base = self.take_from_free(outer, bytes).or_else(|| self.take_from_bump(bytes))?;
        let inner = base + PAGE_SIZE;
        self.record_allocated(inner, pages);
        let pos = self.guarded.binary_search(&inner).unwrap_or_else(|p| p);
        self.guarded.insert(pos, inner);
        Some(inner)
    }

    /// The exact range `[base, base + pages * 4 KiB)`, for a fixed-address
    /// mapping. False, with nothing taken, when any of it is held: a range
    /// handed out (its guard pages included) or reserved at before. A range
    /// wholly outside the window of the allocator is not the allocator to give
    /// or refuse: true, and not recorded. One straddling the window edge
    /// is refused.
    ///
    /// Fixed mappings used to bypass the allocator. One thread reserve
    /// could then be handed a range another thread was fixed-mapping, after
    /// that thread check and before its map, and both mapped it.
    pub fn reserve_at(&mut self, base: u64, pages: u64) -> bool {
        if pages == 0 || !base.is_multiple_of(PAGE_SIZE) {
            return false;
        }
        let Some(end) = pages.checked_mul(PAGE_SIZE).and_then(|b| base.checked_add(b)) else {
            return false;
        };
        if end <= USER_MMAP_BASE || base >= USER_MMAP_END {
            return true;
        }
        if base < USER_MMAP_BASE || end > USER_MMAP_END {
            return false;
        }
        if self.allocated.iter().any(|r| {
            let (from, to) = self.span(r);
            base < to && from < end
        }) {
            return false;
        }
        // Below the bump cursor every page is handed out or free, and free
        // ranges are coalesced, so a free stretch lies in one entry.
        let low_end = end.min(self.bump);
        let carve = if base < low_end {
            match self.free.iter().position(|r| r.base <= base && low_end <= r.base + r.pages * PAGE_SIZE) {
                Some(at) => Some(at),
                None => return false,
            }
        } else {
            None
        };
        if let Some(at) = carve {
            let r = self.free.remove(at);
            let r_end = r.base + r.pages * PAGE_SIZE;
            if low_end < r_end {
                self.insert_free(low_end, (r_end - low_end) / PAGE_SIZE);
            }
            if r.base < base {
                self.insert_free(r.base, (base - r.base) / PAGE_SIZE);
            }
        }
        if end > self.bump {
            if base > self.bump {
                self.insert_free(self.bump, (base - self.bump) / PAGE_SIZE);
            }
            self.bump = end;
        }
        self.record_allocated(base, pages);
        true
    }

    /// The pages a handed-out range holds, its guards included.
    pub(super) fn span(&self, r: &Range) -> (u64, u64) {
        let end = r.base + r.pages * PAGE_SIZE;
        match self.guarded.binary_search(&r.base) {
            Ok(_) => (r.base - PAGE_SIZE, end + PAGE_SIZE),
            Err(_) => (r.base, end),
        }
    }
}

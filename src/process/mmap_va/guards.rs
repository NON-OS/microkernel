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


//! The guard pages around a guarded range.

use super::types::{MmapVa, PAGE_SIZE};

impl MmapVa {
    /// True when `addr` lies in a guard page: the page just below a guarded
    /// range base or just above its end. Nothing maps a guard, so a fault
    /// in one is the overrun it is there to stop, and must not be filled.
    pub fn is_guard(&self, addr: u64) -> bool {
        let page = addr & !(PAGE_SIZE - 1);
        if page.checked_add(PAGE_SIZE).is_some_and(|b| self.guarded.binary_search(&b).is_ok()) {
            return true;
        }
        self.allocated
            .iter()
            .any(|r| r.base + r.pages * PAGE_SIZE == page && self.guarded.binary_search(&r.base).is_ok())
    }

    /// True when `[base, base + pages * 4 KiB)` takes in any of a guarded
    /// range or its guards without being exactly that range. A munmap like
    /// that is refused before anything is unmapped: `release` would refuse
    /// it afterwards, with the pages already gone and the range still held.
    pub fn cuts_guarded(&self, base: u64, pages: u64) -> bool {
        let Some(end) = pages.checked_mul(PAGE_SIZE).and_then(|b| base.checked_add(b)) else {
            return false;
        };
        self.allocated.iter().filter(|r| self.guarded.binary_search(&r.base).is_ok()).any(|r| {
            let (from, to) = self.span(r);
            from < end && base < to && (base, pages) != (r.base, r.pages)
        })
    }

    /// `release` of a guarded range alone, the window a surface view took:
    /// false, and nothing given back, for a plain range or one not handed
    /// out, so the release of a view never frees a mapping of the process.
    pub fn release_guarded(&mut self, base: u64, pages: u64) -> bool {
        self.guarded.binary_search(&base).is_ok() && self.release(base, pages)
    }
}

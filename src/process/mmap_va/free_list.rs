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


//! The free list and the bump cursor behind it.

use super::types::{MmapVa, Range, PAGE_SIZE, USER_MMAP_END, past_device_windows};

impl MmapVa {
    pub(super) fn take_from_free(&mut self, pages: u64, bytes: u64) -> Option<u64> {
        for i in 0..self.free.len() {
            if self.free[i].pages >= pages {
                let base = self.free[i].base;
                if self.free[i].pages == pages {
                    self.free.remove(i);
                } else {
                    self.free[i].base += bytes;
                    self.free[i].pages -= pages;
                }
                return Some(base);
            }
        }
        None
    }

    pub(super) fn take_from_bump(&mut self, bytes: u64) -> Option<u64> {
        let base = past_device_windows(self.bump, bytes)?;
        let end = base.checked_add(bytes)?;
        if end > USER_MMAP_END {
            return None;
        }
        self.bump = end;
        Some(base)
    }

    pub(super) fn record_allocated(&mut self, base: u64, pages: u64) {
        let pos = self.allocated.binary_search_by_key(&base, |r| r.base).unwrap_or_else(|p| p);
        self.allocated.insert(pos, Range { base, pages });
    }

    pub(super) fn drop_allocated(&mut self, base: u64, pages: u64) -> bool {
        match self.allocated.binary_search_by_key(&base, |r| r.base) {
            Ok(pos) if self.allocated[pos].pages == pages => {
                self.allocated.remove(pos);
                true
            }
            _ => false,
        }
    }

    pub(super) fn absorb_tail(&mut self) {
        while let Some(last) = self.free.last().copied() {
            if last.base + last.pages * PAGE_SIZE == self.bump {
                self.bump = last.base;
                self.free.pop();
            } else {
                break;
            }
        }
    }

    pub(super) fn insert_free(&mut self, base: u64, pages: u64) {
        let pos = self.free.binary_search_by_key(&base, |r| r.base).unwrap_or_else(|p| p);
        self.free.insert(pos, Range { base, pages });
        if pos + 1 < self.free.len() {
            let cur = self.free[pos];
            let next = self.free[pos + 1];
            if cur.base + cur.pages * PAGE_SIZE == next.base {
                self.free[pos].pages += next.pages;
                self.free.remove(pos + 1);
            }
        }
        if pos > 0 {
            let prev = self.free[pos - 1];
            let cur = self.free[pos];
            if prev.base + prev.pages * PAGE_SIZE == cur.base {
                self.free[pos - 1].pages += cur.pages;
                self.free.remove(pos);
            }
        }
    }
}

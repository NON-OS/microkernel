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

//! Per-process VA allocator for `MkMmap`. A bump cursor between
//! [`USER_MMAP_BASE`] and [`USER_MMAP_END`] gives fresh ranges; a
//! sorted free list reclaims released ranges and coalesces
//! neighbours so a long-running capsule that mmaps and munmaps
//! does not fragment its address space.
//!
//! A caller-supplied (`addr != 0`) mapping inside the allocator window
//! takes its exact range through [`MmapVa::reserve_at`], under the same lock
//! as [`MmapVa::reserve`], so a fixed mapping and an allocator-chosen one in
//! another thread of the process can never be handed the same pages.
//!
//! A guarded range (`reserve_guarded`) comes with a page before and a page
//! after that the allocator keeps and nobody maps, so a mapping of another
//! the frames of the process (a surface view) is never adjacent to anything else in
//! this address space: an overrun from either side faults. Plain ranges stay
//! unguarded, because the heap maps itself in pieces that must meet end to
//! end (libc heap/span.rs).

extern crate alloc;

use alloc::vec::Vec;

// The two device windows of the broker, by path from this file, so the kernel,
// its host proofs and the extraction crate all read the one definition.
// Only the bounds are used here.
#[allow(dead_code, unreachable_pub)]
#[path = "../hardware/broker/windows.rs"]
mod windows;

const PAGE_SIZE: u64 = 4096;
// Must sit above the PIE load window so an anonymous mmap never lands on
// the image of a capsule: ELF bases span [DEFAULT_PIE_BASE, + EXEC range]
// = [0x40_0000, 0x4040_0000) and images extend further, so the old
// 0x4000_0000 base let the heap map over a capsule loaded near the top.
const USER_MMAP_BASE: u64 = 0x0000_8000_0000;
const USER_MMAP_END: u64 = 0x0000_7000_0000_0000;

#[derive(Clone, Copy)]
struct Range {
    base: u64,
    pages: u64,
}

pub struct MmapVa {
    bump: u64,
    free: Vec<Range>,
    allocated: Vec<Range>,
    /// The bases of the allocated ranges that carry guard pages, sorted.
    guarded: Vec<u64>,
}

impl MmapVa {
    pub const fn new() -> Self {
        Self { bump: USER_MMAP_BASE, free: Vec::new(), allocated: Vec::new(), guarded: Vec::new() }
    }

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
        if pages == 0 || base % PAGE_SIZE != 0 {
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
    fn span(&self, r: &Range) -> (u64, u64) {
        let end = r.base + r.pages * PAGE_SIZE;
        match self.guarded.binary_search(&r.base) {
            Ok(_) => (r.base - PAGE_SIZE, end + PAGE_SIZE),
            Err(_) => (r.base, end),
        }
    }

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
    fn release_part(&mut self, base: u64, pages: u64) -> bool {
        let Some(end) = pages.checked_mul(PAGE_SIZE).and_then(|b| base.checked_add(b)) else {
            return false;
        };
        if base % PAGE_SIZE != 0 {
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
    fn give_back(&mut self, base: u64, pages: u64) {
        if base + pages * PAGE_SIZE == self.bump {
            self.bump = base;
            self.absorb_tail();
        } else {
            self.insert_free(base, pages);
        }
    }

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

    fn take_from_free(&mut self, pages: u64, bytes: u64) -> Option<u64> {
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

    fn take_from_bump(&mut self, bytes: u64) -> Option<u64> {
        let base = past_device_windows(self.bump, bytes)?;
        let end = base.checked_add(bytes)?;
        if end > USER_MMAP_END {
            return None;
        }
        self.bump = end;
        Some(base)
    }

    fn record_allocated(&mut self, base: u64, pages: u64) {
        let pos = self.allocated.binary_search_by_key(&base, |r| r.base).unwrap_or_else(|p| p);
        self.allocated.insert(pos, Range { base, pages });
    }

    fn drop_allocated(&mut self, base: u64, pages: u64) -> bool {
        match self.allocated.binary_search_by_key(&base, |r| r.base) {
            Ok(pos) if self.allocated[pos].pages == pages => {
                self.allocated.remove(pos);
                true
            }
            _ => false,
        }
    }

    fn absorb_tail(&mut self) {
        while let Some(last) = self.free.last().copied() {
            if last.base + last.pages * PAGE_SIZE == self.bump {
                self.bump = last.base;
                self.free.pop();
            } else {
                break;
            }
        }
    }

    fn insert_free(&mut self, base: u64, pages: u64) {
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

/// The first base at or after `addr` whose `bytes` touch neither of the
/// broker device windows, which lie inside the window of this allocator. A range
/// handed out over one was a page teardown and scrub took for a device and
/// never zeroed or freed (NKA-2026-041). The windows are in address order,
/// so one pass steps past each in turn.
fn past_device_windows(addr: u64, bytes: u64) -> Option<u64> {
    let mut base = addr;
    for (lo, hi) in [
        (windows::USER_MMIO_BASE, windows::USER_MMIO_END),
        (windows::USER_DMA_BASE, windows::USER_DMA_END),
    ] {
        let end = base.checked_add(bytes)?;
        if base < hi && end > lo {
            base = hi;
        }
    }
    Some(base)
}

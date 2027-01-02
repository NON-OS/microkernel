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

//! The kernel's page-table pool (nonos-ro-page-tables): 2 MiB blocks of
//! table frames kept in a book (table_book.rs). A block is carved from a
//! run of 1023 frames, the head and tail given back; when no run is free,
//! or the book holds all it may, no table is given. Once the pool's own
//! tables run (table_takeover.rs) each block is read-only in the direct
//! map, written only through the window, before any frame of it is given;
//! a block that cannot be made so is given back and no table is given.

use super::table_book::Book;
use super::table_grow::{carve, take_or_grow};
use super::table_guard::{find, guarded};
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::layout::{DIRECTMAP_BASE, DIRECTMAP_SIZE};
use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;

/// A run that always holds one aligned 2 MiB block.
const RUN: usize = 1023;

static BOOK: Mutex<Book> = Mutex::new(Book::new());
/// Set once the pool's tables run: every block from then on is guarded.
static GUARDED: AtomicBool = AtomicBool::new(false);

/// A table frame of the pool, or None when it cannot grow (table_book.rs).
pub(super) fn take() -> Option<PhysAddr> {
    take_or_grow(|| BOOK.lock(), grow, release).map(PhysAddr::new)
}

/// Whether `pa` was a pool frame in use, now free again.
pub(super) fn give(pa: PhysAddr) -> bool {
    BOOK.lock().give(pa.as_u64())
}

/// Entry `i` of the table at physical `pa`, through the direct map.
pub(super) fn slot(pa: u64, i: usize) -> Option<*mut u64> {
    (pa < DIRECTMAP_SIZE && i < 512).then(|| (DIRECTMAP_BASE + pa + i as u64 * 8) as *mut u64)
}

/// Make `block` read-only (`ro`) or writable in the direct map of `root`;
/// false when its entry there is not a 2 MiB leaf of it (table_guard.rs).
pub(super) fn guard(root: u64, block: u64, ro: bool) -> bool {
    // SAFETY: tables of a tree the kernel built, read through the direct
    // map, which maps every frame below its size (`slot`).
    let read = |t, i| slot(t, i).map(|p| unsafe { core::ptr::read_volatile(p) });
    let Some((table, i, level)) = find(root, DIRECTMAP_BASE + block, &read) else { return false };
    let Some(v) = read(table, i).and_then(|e| guarded(e, level, block, ro)) else { return false };
    match slot(table, i) {
        // SAFETY: the entry just read, of a table only paging writes.
        Some(p) => super::entry_store::store(unsafe { &mut *p }, v),
        None => return false,
    }
    true
}

/// Every block of the book read-only in the direct map of `root`.
pub(super) fn guard_all(root: u64) -> bool {
    BOOK.lock().blocks().iter().all(|&b| guard(root, b, true))
}

/// From now on each new block is guarded in the running tree.
pub(super) fn start_guarding() {
    GUARDED.store(true, Ordering::Release);
}

/// Drop the direct-map translation of `block` on every CPU.
fn flush(block: u64) {
    let asid = crate::memory::paging::constants::KERNEL_ASID;
    super::manager::flush_tlb_one_smp(VirtAddr::new(DIRECTMAP_BASE + block), asid);
}

/// A fresh 2 MiB block, its run's head and tail given back, guarded.
fn grow() -> Option<u64> {
    let flags = crate::memory::phys::AllocFlags::empty();
    let start = crate::memory::phys::alloc_contiguous(RUN, flags)?;
    let Some((base, head, tail)) = carve(start, RUN as u64) else {
        let _ = crate::memory::phys::free_contiguous(start, RUN);
        return None;
    };
    for (at, frames) in [head, tail] {
        if frames != 0 {
            let _ = crate::memory::phys::free_contiguous(at, frames as usize);
        }
    }
    if GUARDED.load(Ordering::Acquire) {
        if !guard(crate::arch::paging::read_root(), base, true) {
            let _ = crate::memory::phys::free_contiguous(base, 512);
            return None;
        }
        flush(base);
    }
    Some(base)
}

/// A block the book refused, writable again and given back. One that stays
/// read-only is kept out of use: its next owner would fault writing it.
fn release(base: u64) {
    if GUARDED.load(Ordering::Acquire) {
        if !guard(crate::arch::paging::read_root(), base, false) {
            return;
        }
        flush(base);
    }
    let _ = crate::memory::phys::free_contiguous(base, 512);
}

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

//! `reserve_va` and `own_asid`: find the address space the calling thread
//! runs in and a free range in it for an `addr == 0` mmap.

use core::sync::atomic::Ordering;

use crate::memory::paging::manager::api::{lookup_asid_for_cr3, lookup_asid_for_process};
use crate::process::current_process;
use crate::process::ProcessControlBlock;

/*
 * VA for an `addr == 0` mmap: a range from the per-process allocator that
 * holds no present page, so the mapping never overwrites the image, the
 * stack or any other live mapping of the caller.
 *
 * A thread owns no address-space entry: it runs on its process's tables.
 * Looked up by its own pid it found none, so every mmap a worker thread
 * made was refused (ENOMEM) once the process's heap needed a new segment;
 * the upstream std tests, which libtest starts from a worker, failed every
 * one that way. Its address space is found by the tables it runs on, as the
 * broker finds a thread holder's (hardware::broker::holder_space).
 */
pub(crate) fn reserve_va(pages: u64) -> Option<u64> {
    let pcb = current_process()?;
    pcb.reserve_unmapped(pages, asid_of(&pcb)?)
}

/// The address space of the calling thread, by the tables it runs on.
pub(crate) fn own_asid() -> Option<u32> {
    asid_of(&*current_process()?)
}

/// The address space `pcb` runs in: its own, or a thread's process's, found
/// by the tables it runs on.
fn asid_of(pcb: &ProcessControlBlock) -> Option<u32> {
    lookup_asid_for_process(pcb.pid).or_else(|| {
        let tables = pcb.cr3.load(Ordering::Acquire);
        (tables != 0).then(|| lookup_asid_for_cr3(tables)).flatten()
    })
}

/*
 * As `reserve_va`, with an unmapped guard page on each side that nothing is
 * ever handed (MkMmap's MAP_GUARDED). munmap of exactly the range returns
 * the guards with it.
 */
pub(crate) fn reserve_va_guarded(pages: u64) -> Option<u64> {
    let pcb = current_process()?;
    pcb.reserve_unmapped_guarded(pages, asid_of(&pcb)?)
}

/*
 * The exact range of an `addr != 0` mmap, from the same allocator under the
 * same lock, so it and another thread's `addr == 0` mmap are never handed the
 * same pages (MmapVa::reserve_at). False when any of it is held already.
 */
pub(crate) fn reserve_fixed(base: u64, pages: u64) -> bool {
    current_process().is_some_and(|pcb| pcb.mmap_va.lock().reserve_at(base, pages))
}

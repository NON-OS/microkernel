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

//! `sys_munmap`: refuses ranges outside user space, broker device windows,
//! the shared clock page or part of a guarded range, then unmaps the pages
//! and frees their frames.

use crate::memory::paging::manager::api::trim_relro_in_asid;
use crate::process::current_pid;
use crate::syscall::microkernel::errnos::ERRNO_INVAL;

use super::accounting::record_munmap;
use super::consts::{is_user_space, MAX_MMAP_SIZE, PAGE_SIZE};
use super::space_lock::hold_own;
use super::va::{cuts_guarded, release_va, unmap_range};

pub fn sys_munmap(addr: u64, length: usize) -> i64 {
    if addr == 0 || length == 0 {
        return ERRNO_INVAL;
    }
    if addr % PAGE_SIZE as u64 != 0 {
        return ERRNO_INVAL;
    }
    // Bound the range to user space, symmetric with sys_mmap. Without this an
    // out-of-range or oversized request would drive unmap_page/deallocate_frame
    // over kernel addresses, and addr + i * PAGE_SIZE below could wrap.
    if length > MAX_MMAP_SIZE || !is_user_space(addr, length) {
        return ERRNO_INVAL;
    }
    // Device register and DMA buffer pages go back through the broker only:
    // freed here, their frames would reach the allocator while the device
    // could still reach them (broker::windows).
    if crate::hardware::broker::touches_device_window(addr, length as u64) {
        return ERRNO_INVAL;
    }
    // The clock page is shared by every capsule: unmapped here, its frame
    // would be freed while the others still read it (sys::clock::page).
    if touches_clock_page(addr, length as u64) {
        return ERRNO_INVAL;
    }
    let pages = ((length + PAGE_SIZE - 1) / PAGE_SIZE) as u64;
    // A guarded range comes back whole or not at all. Refused here, before
    // the unmap: the release below refused it too, but only after its pages
    // were gone, and the call still answered 0.
    if cuts_guarded(addr, pages) {
        return ERRNO_INVAL;
    }
    let pid = current_pid().unwrap_or(0);
    // Under the lock of the space, so no MkMprotect is between its check of
    // these pages and the end of its round (space_lock.rs). With no slot
    // for the lock nothing is unmapped.
    let held = match hold_own() {
        Ok(held) => held,
        Err(errno) => return errno,
    };
    let gone = unmap_range(pid, addr, pages);
    // What came off the tables comes off the share of the space (frame_share).
    if let Some((asid, _)) = &held {
        super::frame_share::uncharge(*asid, gone);
    }
    // A RELRO span unmapped is RELRO no more: what is mapped there next is
    // judged as any page (relro_trim.rs).
    if let Some((asid, _)) = &held {
        trim_relro_in_asid(*asid, addr, addr + pages * PAGE_SIZE as u64);
    }
    drop(held);
    if !release_va(addr, pages) {
        crate::sys::serial::println(b"[MUNMAP] release_va_failed");
    }
    // Only what was mapped comes off the books, and a call that unmapped
    // nothing writes no line: an unbounded loop of empty munmaps held the
    // serial lock once per call (NKA-2026-163).
    // mmap recorded the byte length asked for, so no more than that comes
    // off for a range that was mapped whole.
    if gone > 0 {
        let unmapped = (gone * PAGE_SIZE as u64).min(length as u64) as usize;
        record_munmap(pid, unmapped, addr);
    }
    0
}

fn touches_clock_page(addr: u64, length: u64) -> bool {
    let page = crate::sys::clock::page::VA;
    addr < page + PAGE_SIZE as u64 && addr.saturating_add(length) > page
}

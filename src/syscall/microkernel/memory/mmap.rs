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

use crate::process::current_pid;
use crate::syscall::microkernel::errnos::{ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM};

use super::accounting::record_mmap;
use super::consts::{flags_refused, is_user_space, MAP_GUARDED, MAX_MMAP_SIZE, PAGE_SIZE};
use super::perms::page_permissions;
use super::space_lock::hold_own;
use super::va::{any_mapped, map_fresh, release_va, reserve_fixed, reserve_va, reserve_va_guarded};
pub fn sys_mmap(addr: u64, length: usize, prot: u32, _flags: u32) -> i64 {
    let pid = current_pid().unwrap_or(0);
    if length == 0 || length > MAX_MMAP_SIZE {
        return ERRNO_INVAL;
    }
    // The flags argument carries the protection bits and MAP_GUARDED
    // (consts.rs flags_refused says what is refused, and why).
    if flags_refused(addr, prot) {
        return ERRNO_INVAL;
    }
    let guarded = prot & MAP_GUARDED != 0;
    if addr != 0 && !is_user_space(addr, length) {
        return ERRNO_PERM;
    }
    // The windows of the broker are the broker to fill: a fixed mapping there
    // would sit where a grant is placed next (broker::windows).
    if addr != 0 && crate::hardware::broker::touches_device_window(addr, length as u64) {
        return ERRNO_PERM;
    }
    // A fixed address must be page aligned; an unaligned hint would otherwise
    // be mapped at the containing page yet returned verbatim.
    if addr != 0 && (addr & (PAGE_SIZE as u64 - 1)) != 0 {
        return ERRNO_INVAL;
    }
    let pages = ((length + PAGE_SIZE - 1) / PAGE_SIZE) as u64;
    // PROT_NONE maps the page without the user bit (perms.rs).
    let perms = page_permissions(prot & !MAP_GUARDED);
    let allocator_owned = addr == 0;
    let base = if allocator_owned {
        match if guarded { reserve_va_guarded(pages) } else { reserve_va(pages) } {
            Some(b) => b,
            None => return ERRNO_NOMEM,
        }
    } else {
        addr
    };
    // Under the lock of the space from the check of the range to the end of
    // a rollback, as munmap: a rollback unmaps pages, so one outside the lock
    // could take a page MkMprotect has judged before it changes it. With
    // no slot for the lock nothing is mapped, and a range the allocator
    // chose goes back to it.
    let held = match hold_own() {
        Ok(held) => held,
        Err(errno) => {
            if allocator_owned && !release_va(base, pages) {
                crate::sys::serial::println(b"[MMAP] release_va_failed");
            }
            return errno;
        }
    };
    // Refuse to map over an already-present page in the fixed-address case:
    // overwriting the PTE would orphan the previous frame and corrupt the
    // the address space of the caller. Allocator-chosen ranges are always fresh.
    if !allocator_owned && any_mapped(base, pages) {
        return ERRNO_INVAL;
    }
    // A fixed range is taken from the allocator of the process too, under its
    // lock, so another thread allocator-chosen mmap cannot be handed it
    // between the check above and the map below.
    if !allocator_owned && !reserve_fixed(base, pages) {
        return ERRNO_INVAL;
    }
    // The pages are charged to the space before they are taken, and refused
    // past its share (frame_share): the range goes back, nothing is mapped.
    let asid = held.as_ref().map(|(asid, _)| *asid);
    if let Some(asid) = asid {
        if !super::frame_share::charge(asid, pages) {
            super::accounting::refused_short(pid, pages, "its share");
            if !release_va(base, pages) && allocator_owned {
                crate::sys::serial::println(b"[MMAP] release_va_failed");
            }
            return ERRNO_NOMEM;
        }
    }
    let mapped = map_fresh(base, pages, perms);
    drop(held);
    if let Err(errno) = mapped {
        if errno == ERRNO_NOMEM {
            super::accounting::refused_short(pid, pages, "no frames");
        }
        if let Some(asid) = asid {
            super::frame_share::uncharge(asid, pages);
        }
        // A fixed range outside the window of the allocator was never recorded,
        // so only an allocator-chosen one owes a release.
        if !release_va(base, pages) && allocator_owned {
            crate::sys::serial::println(b"[MMAP] release_va_failed");
        }
        return errno;
    }
    record_mmap(pid, length, base);
    base as i64
}

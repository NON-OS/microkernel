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

//! `sys_mprotect` (MkMprotect): new protection for pages of the caller,
//! their frames and contents kept. Every page is judged before any changes
//! (protect_rule.rs), in chunks of bounded memory (protect_chunks.rs),
//! under the lock of the address space (space_lock.rs), which is held
//! until the TLB round of the last chunk has ended on every CPU that runs it.

use crate::kernel_core::surface_registry::pin::busy;
use crate::memory::addr::VirtAddr;
use crate::memory::paging::manager::api::reprotect_span_in_asid;
use crate::syscall::microkernel::errnos::{ERRNO_ACCES, ERRNO_INVAL, ERRNO_NOMEM};

use super::consts::PAGE_SIZE;
use super::perms::page_permissions;
use super::protect_chunks::judge_then_change;
use super::protect_rule::{call_pages, first_refusal, Refusal};
use super::protect_view::View;
use super::space_lock::hold_own;
use super::va::before_page;

pub fn sys_mprotect(addr: u64, length: usize, prot: u64) -> i64 {
    // A bit past the low 32 is an unknown bit, refused EINVAL in its place
    // in the order, never cut off.
    let prot = u32::try_from(prot).unwrap_or(u32::MAX);
    let (start, pages) = match call_pages(addr, length, prot) {
        Ok(Some(span)) => span,
        Ok(None) => return 0,
        Err(refusal) => return errno(refusal),
    };
    let (asid, _space) = match hold_own() {
        Ok(Some(held)) => held,
        Ok(None) => return ERRNO_NOMEM,
        Err(errno) => return errno,
    };
    // A register of these pages as a surface is refused while the call runs
    // (pin::busy), so a page judged no surface frame stays one.
    let _busy = busy::begin(start, pages * PAGE_SIZE as u64);
    let at = |first: u64| start + first * PAGE_SIZE as u64;
    let read = |first: u64, count: u64| {
        let between = |i: usize| before_page(first as usize + i);
        View::read(asid, at(first), count, between).ok_or(ERRNO_NOMEM)
    };
    let judge = |view: &View, count: u64| {
        let pages = (0..count as usize).map(|i| view.page(i));
        first_refusal(pages, prot).map_or(Ok(()), |refusal| Err(errno(refusal)))
    };
    // Every page was found present, 4 KiB and changeable, and the lock keeps
    // it so: munmap and the rollback of mmap take it, and nothing else of the
    // caller takes a present page away. The change asks each leaf for the
    // frame it was judged on all the same, and stops at one that maps
    // another: that page and those after it stay as they were, those before
    // it were judged on the frame they keep, and the call answers ENOMEM, as
    // Linux does for a page gone from the range.
    let perms = page_permissions(prot);
    let change = |first: u64, count: u64, view: &View| {
        let between = |i: usize| before_page(first as usize + i);
        let n = count as usize;
        let span = VirtAddr::new(at(first));
        if reprotect_span_in_asid(asid, span, n, perms, |i| view.frame(i), between) != n {
            crate::sys::serial::println(b"[MPROTECT] page_unchanged");
            return Err(ERRNO_NOMEM);
        }
        Ok(())
    };
    judge_then_change(pages, read, judge, change).map_or_else(|errno| errno, |()| 0)
}

fn errno(refusal: Refusal) -> i64 {
    match refusal {
        Refusal::Inval => ERRNO_INVAL,
        Refusal::NoMem => ERRNO_NOMEM,
        Refusal::Acces => ERRNO_ACCES,
    }
}

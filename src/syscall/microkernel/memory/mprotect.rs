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
//! (protect_rule.rs), in chunks of bounded memory (protect_chunks.rs,
//! protect_range.rs), under the lock of the address space (space_lock.rs),
//! which is held until the TLB round of the last chunk has ended on every
//! CPU that runs it.

use crate::kernel_core::surface_registry::pin::busy;
use crate::memory::addr::VirtAddr;
use crate::memory::paging::manager::api::reprotect_span_in_asid;
use crate::memory::paging::PagePermissions;
use crate::syscall::microkernel::errnos::ERRNO_NOMEM;

use super::consts::PAGE_SIZE;
use super::perms::page_permissions;
use super::protect_range::{errno, protect, Space};
use super::protect_rule::{call_pages, PageNow};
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
    // Every page was found present, 4 KiB and changeable, and the lock keeps
    // it so: munmap and the rollback of mmap take it, and nothing else of the
    // caller takes a present page away. The change asks each leaf for the
    // frame it was judged on all the same (protect_range.rs).
    let own = Own { asid, perms: page_permissions(prot) };
    protect(&own, start, pages, prot).map_or_else(|errno| errno, |()| 0)
}

/// The address space of the caller, held, and the permissions asked for.
struct Own {
    asid: u32,
    perms: PagePermissions,
}

impl Space for Own {
    type View = View;

    fn view(&self, pages: u64) -> Option<View> {
        View::new(pages)
    }

    fn read(&self, view: &mut View, at: u64, count: u64, between: &dyn Fn(usize)) {
        view.read(self.asid, at, count, between);
    }

    fn page(view: &View, i: usize) -> Option<PageNow> {
        view.page(i)
    }

    fn change(&self, at: u64, count: u64, view: &View, between: &dyn Fn(usize)) -> usize {
        let (span, n) = (VirtAddr::new(at), count as usize);
        reprotect_span_in_asid(self.asid, span, n, self.perms, |i| view.frame(i), between)
    }

    fn between(&self, i: usize) {
        before_page(i);
    }

    fn unchanged(&self) {
        crate::sys::serial::println(b"[MPROTECT] page_unchanged");
    }
}

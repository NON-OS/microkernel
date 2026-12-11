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

//! A page of a lazy span, backed the first time it is touched: by the guest,
//! through a fault (`fault`), or by its supervisor, through a peer call that
//! reads or writes it (`resolve`). Either way under the peer lock of the guest.

use core::sync::atomic::Ordering::Relaxed;

use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::frame_alloc;
use crate::memory::paging::manager::{map_page_in_asid, translate_in_asid};

use super::super::peer_guard::{PAGE, PROT_NONE};
use super::super::peer_protect::perms_of;

/// A guest not-present data fault at `va`: true when a lazy span covers
/// it and the page is backed now, so the access is retried. False for any
/// other process, any other page, or no frame to give.
pub fn fault(va: u64) -> bool {
    let Some(pid) = crate::process::current_pid() else {
        return false;
    };
    /* The address space of a thread is that of its process, found by the pid of the process. */
    let Some(leader) = crate::process::with_process(pid, |p| p.tgid.load(Relaxed)) else {
        return false;
    };
    if !super::super::registry::is_foreign(leader) {
        return false;
    }
    let Some((asid, _held)) = super::super::peer_lock::hold(leader) else {
        return false;
    };
    /* A page the guest may not touch is not backed for its touch. */
    let page = va & !(PAGE - 1);
    super::covering(asid, page).is_some_and(|p| p & PROT_NONE == 0) && resolve(asid, page).is_some()
}

/// The frame behind `page` of `asid`, backed first when a lazy span covers
/// it, with the protection of that span (present to the kernel alone for none).
/// The caller holds the peer lock of the guest. A page backed so is not in the
/// guest resident count, as the first touch of a reservation is not
/// (guest_stats.rs).
pub(in crate::process::foreign) fn resolve(asid: u32, page: u64) -> Option<PhysAddr> {
    if let Some(phys) = translate_in_asid(asid, VirtAddr::new(page)) {
        return Some(phys);
    }
    let prot = super::covering(asid, page)?;
    let frame = frame_alloc::allocate_frame()?;
    frame_alloc::zero_frame(frame);
    if map_page_in_asid(asid, VirtAddr::new(page), frame, perms_of(prot)).is_err() {
        let _ = frame_alloc::deallocate_frame(frame);
        return None;
    }
    Some(frame)
}

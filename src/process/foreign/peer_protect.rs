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

//! Changing the protection of pages a guest already has.

use crate::kernel_core::surface_registry::pin::pin_guest::unpin_meeting;
use crate::memory::paging::types::PagePermissions;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL};

use super::peer_prot::wx_refused;
use super::peer_guard::{
    in_user_half, supervised_asid, MAX_SPAN, PAGE, PROT_EXEC, PROT_NONE, PROT_WRITE,
};

fn span_ok(addr: u64, len: u64) -> bool {
    len != 0 && len <= MAX_SPAN && addr % PAGE == 0 && in_user_half(addr, len)
}

/// `MkPeerProtect`: set the protection of `[addr, addr + len)` in a guest the
/// caller supervises. A surface pinned over the span is unpinned first, so
/// no pinned page is ever executable or out of the guest's reach.
pub fn sys_peer_protect(pid: u64, addr: u64, len: u64, prot: u64) -> i64 {
    let Some(caller) = crate::process::current_pid() else {
        return ERRNO_INVAL;
    };
    let (asid, _held) = match supervised_asid(caller, pid) {
        Ok(pair) => pair,
        Err(e) => return e,
    };
    // Refused before anything changes: no surface is unpinned and no lazy
    // span records a protection the kernel would not map (peer_prot.rs).
    if !span_ok(addr, len) || wx_refused(prot) {
        return ERRNO_INVAL;
    }
    unpin_meeting(crate::hardware::broker::holder_of(pid as u32), addr, len);
    super::lazy::reprotect(asid, addr, addr + len, prot);
    match super::lazy::protect(asid, addr, len, perms_of(prot)) {
        true => 0,
        false => ERRNO_FAULT,
    }
}

pub(super) fn perms_of(prot: u64) -> PagePermissions {
    /*
     * Not USER: present for the kernel, which copies it at fork and frees it
     * at teardown, and absent for every access the guest makes.
     */
    if prot & PROT_NONE != 0 {
        return PagePermissions::READ;
    }
    let mut perms = PagePermissions::READ | PagePermissions::USER;
    if prot & PROT_WRITE != 0 {
        perms = perms | PagePermissions::WRITE;
    }
    if prot & PROT_EXEC != 0 {
        perms = perms | PagePermissions::EXECUTE;
    }
    perms
}

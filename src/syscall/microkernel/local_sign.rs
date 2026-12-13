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

//! `MkLocalSign`: a trailer for something this machine is installing. No
//! trailer for a process held to a root, of a tool namespace, or with no
//! live record (ADR 0006, the mask page): EPERM before any byte is read.

use crate::security::local_build::sign;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM};

use super::local_image::{digest_in, within_own_authority};

/// `MkLocalSign(elf_ptr, elf_len, caps, out_ptr, out_len)`.
pub fn sys_local_sign(elf_ptr: u64, elf_len: u64, caps: u64, out_ptr: u64, out_len: u64) -> i64 {
    if refused(crate::process::current_process_id()) {
        return ERRNO_PERM;
    }
    let digest = match digest_in(elf_ptr, elf_len) {
        Ok(digest) => digest,
        Err(e) => return e,
    };
    if !within_own_authority(caps) {
        return ERRNO_PERM;
    }
    let trailer = match sign(&digest, caps) {
        Ok(t) => t,
        Err(_) => return ERRNO_PERM,
    };
    let needed = trailer.len() as i64;
    if out_len == 0 {
        return needed;
    }
    if (out_len as usize) < trailer.len() {
        return ERRNO_INVAL;
    }
    match crate::usercopy::copy_to_user(out_ptr, &trailer) {
        Ok(()) => needed,
        Err(_) => ERRNO_FAULT,
    }
}

/// Whether the process `pid`, never one of its threads, is refused a trailer
/// whatever it asks: no pid, rooted, or a tool namespace. A pid with no live
/// record reads as both (tool_mark.rs).
fn refused(pid: Option<u32>) -> bool {
    let Some(pid) = pid else { return true };
    crate::process::rooted(pid) || crate::process::tool_namespace(pid)
}

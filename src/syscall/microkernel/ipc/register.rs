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

//! `sys_service_register`: reads a bounded service name, refuses locally
//! built programs and names `register_allowed` denies, and registers the
//! name and port for the caller.

use crate::capabilities::Capability;
use crate::process::current_pid;
use crate::services::registry::{register_endpoint, required_caps, RegError};
use crate::syscall::microkernel::errnos::{
    ERRNO_BUSY, ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM,
};

const NAME_MAX: usize = 64;

/// `MkServiceRegister(name_ptr, name_len, port)`.
pub fn sys_service_register(name_ptr: u64, name_len: usize, port: u32) -> i64 {
    if name_len == 0 || name_len > NAME_MAX || port == 0 {
        return ERRNO_INVAL;
    }
    if crate::usercopy::validate_user_read(name_ptr, name_len).is_err() {
        return ERRNO_FAULT;
    }
    let pid = match current_pid() {
        Some(p) => p,
        None => return ERRNO_PERM,
    };
    // The name is held on the stack, at most NAME_MAX bytes: it asks the
    // heap for nothing.
    let mut held = [0u8; NAME_MAX];
    let name_buf = &mut held[..name_len];
    if crate::usercopy::copy_from_user(name_ptr, name_buf).is_err() {
        return ERRNO_FAULT;
    }
    let name = match core::str::from_utf8(name_buf) {
        Ok(s) => s,
        Err(_) => return ERRNO_INVAL,
    };
    // A program this machine built is a client of the file service only; it
    // serves nothing, so it registers no name.
    if crate::process::is_local_build(crate::services::registry::caller_group().unwrap_or(pid)) {
        return ERRNO_PERM;
    }
    if let Err(e) = super::register_allowed::allowed(name, port, pid) {
        return e;
    }
    match register_endpoint(name, port, pid, required_caps(name, Capability::IPC.bit())) {
        Ok(()) => 0,
        Err(RegError::Full) => ERRNO_NOMEM,
        Err(RegError::Exists) => ERRNO_BUSY,
        Err(RegError::PermissionDenied) => ERRNO_PERM,
        Err(RegError::NotFound) => ERRNO_INVAL,
    }
}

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

//! Request another window instance of an embedded app capsule named by the
//! caller. The SpawnWindow capability is enforced by the syscall cap table
//! before this runs. The spawn itself is heavy (address space, ELF load,
//! stacks) and must not run inline in the caller's syscall context, which
//! corrupts the caller. So this only maps the name to an app and queues the
//! request; init performs the spawn in its own context and the window
//! appears a tick later. See `userspace::init::instance_spawn`.

use super::errnos::{ERRNO_ACCES, ERRNO_BUSY, ERRNO_INVAL, ERRNO_NOENT, ERRNO_ROFS};
use crate::usercopy::{read_user_bytes, validate_user_read};

// Handle names are short; cap the copy so a bad length can never over-read.
const MAX_NAME: usize = 48;

pub fn sys_spawn_instance(name_ptr: u64, name_len: u64) -> i64 {
    let n = name_len as usize;
    if n == 0 || n > MAX_NAME {
        return ERRNO_INVAL;
    }
    if validate_user_read(name_ptr, n).is_err() {
        return ERRNO_INVAL;
    }
    let bytes = match read_user_bytes(name_ptr, n) {
        Ok(b) => b,
        Err(_) => return ERRNO_INVAL,
    };
    let name = match core::str::from_utf8(&bytes) {
        Ok(s) => s,
        Err(_) => return ERRNO_INVAL,
    };
    let result = queue_by_name(name);
    // Land every request in the boot log so the on-demand path is observable.
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[SPAWN-INSTANCE] queued ").str(name.as_bytes());
    l.str(if result >= 0 { b" -> ok" } else { b" -> fail" }).end();
    result
}

/*
 * Map a handle to an app that declares instance endpoints, and queue it.
 * An unknown handle is rejected, and so is an app the person turned off at
 * setup, or the installer where kernel setup keeps nothing on a disk; a full
 * queue asks the caller to retry.
 */
fn queue_by_name(name: &str) -> i64 {
    use crate::userspace::init::{app_window_off, request_instance, PendingApp};
    let Some(app) = PendingApp::named(name) else {
        return ERRNO_NOENT;
    };
    if app_window_off(app) {
        return ERRNO_ACCES;
    }
    if app == PendingApp::Install && crate::boot::handoff::setup().keeps_nothing() {
        return ERRNO_ROFS;
    }
    if request_instance(app) {
        0
    } else {
        ERRNO_BUSY
    }
}

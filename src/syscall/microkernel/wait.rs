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

//! `sys_wait`: waits in 5 ms slices for the child of the caller to exit and
//! returns its code, reaping an already-exited child, with `ECHILD` for a
//! pid that is not that of the caller.

use super::errnos::{ERRNO_CHILD, ERRNO_INVAL, ERRNO_TIMEDOUT};
use super::narrow::u32_arg;
use crate::process::{current_pid, exit_status, get_parent_pid};

const SLICE_MS: u64 = 5;

pub fn sys_wait(pid: u64, timeout_ms: u64) -> i64 {
    let caller = current_pid().unwrap_or(0);
    if caller == 0 {
        return ERRNO_CHILD;
    }
    // The parent is the process of the caller; the thread asking is the one that
    // sleeps between looks.
    let process = crate::process::current_process_id().unwrap_or(caller);
    let Some(pid) = u32_arg(pid) else {
        return ERRNO_INVAL;
    };
    match get_parent_pid(pid) {
        Some(parent) if parent == process => {}
        Some(_) => return ERRNO_CHILD,
        None => {
            return match crate::process::exit::reap_exit_status_for(pid, process) {
                Some(code) => code as i64,
                None => ERRNO_CHILD,
            };
        }
    }
    let deadline = crate::time::timestamp_millis().saturating_add(timeout_ms);
    loop {
        if let Some(code) = exit_status(pid) {
            return code as i64;
        }
        if crate::time::timestamp_millis() >= deadline {
            return ERRNO_TIMEDOUT;
        }
        sleep_slice(caller);
    }
}

fn sleep_slice(pid: u32) {
    let wake = crate::time::timestamp_millis().saturating_add(SLICE_MS);
    crate::sched::sleep_until(pid, wake);
    crate::sched::yield_now();
}

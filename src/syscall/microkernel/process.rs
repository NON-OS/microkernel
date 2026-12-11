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

//! Process syscalls: `sys_exit` (logging a non-zero code with the process
//! name), `sys_yield`, `sys_getpid` and kin, and re-exports for pid liveness,
//! args, file root, threads, TLS and thread names.

use super::errnos::{ERRNO_INVAL, ERRNO_PERM};
use crate::process::current_pid;

mod alive;
mod args;
mod args_join;
mod file_root;
mod thread;
mod thread_name;

pub use alive::sys_pid_alive;
pub use args::sys_args;
pub use file_root::sys_file_root;
pub use thread::{sys_set_tls, sys_thread_spawn};
pub use thread_name::sys_thread_name;

/// MkExit ends the calling thread; MkExitGroup (`group`) its whole process,
/// from any of its threads (`process::exit::end_group_on_exit`).
pub fn sys_exit(code: i32, group: bool) -> i64 {
    let Some(pid) = current_pid() else {
        return ERRNO_INVAL;
    };
    // A non-zero code is the one trace a silent capsule leaves: name it.
    if code != 0 {
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[EXIT] code=").dec(code as u64).str(b" ");
        let _ = crate::process::with_process(pid, |pcb| {
            l.who(pcb.name.lock().as_bytes());
        });
        l.end();
    }
    if group {
        crate::process::exit::end_group_on_exit(code)
    }
    crate::process::exit::exit_and_yield(code, false)
}

pub fn sys_yield() -> i64 {
    crate::sched::yield_now();
    0
}

pub fn sys_getpid() -> i64 {
    match current_pid() {
        Some(pid) => pid as i64,
        None => ERRNO_PERM,
    }
}

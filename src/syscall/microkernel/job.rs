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

//! `MkJob`: stop or continue one of the caller's own child processes, for a
//! shell's job control (docs/kernel/job-control-stop.md). What may be done
//! is decided in `job_decide`; this reads the facts it needs and acts.

use super::errnos::ERRNO_AGAIN;
use super::job_decide::{authorize, decode, Act, Facts};
use crate::process::{current_pid, get_parent_pid, get_process, ProcessState};

pub fn sys_job(pid: u64, op: u64) -> i64 {
    let (pid, op) = match decode(pid, op) {
        Ok(decoded) => decoded,
        Err(errno) => return errno,
    };
    let caller = current_pid().unwrap_or(0);
    let target = get_process(pid);
    let facts = Facts {
        caller_tgid: get_process(caller).map_or(0, |p| p.thread_group_id()),
        parent: get_parent_pid(pid),
        target_tgid: target.as_ref().map_or(0, |p| p.thread_group_id()),
        foreign: crate::process::foreign::supervisor_of(pid).is_some(),
        ended: target.as_ref().is_none_or(|p| {
            matches!(*p.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_))
        }),
    };
    match authorize(caller, op, facts) {
        Err(errno) => errno,
        Ok(Act::Nothing) => 0,
        Ok(Act::Stop { tgid }) => match crate::process::job::stop_group(caller, tgid) {
            Ok(()) => 0,
            Err(crate::process::job::StopRefused) => ERRNO_AGAIN,
        },
        Ok(Act::Continue { tgid }) => {
            crate::process::job::continue_group(tgid);
            0
        }
    }
}

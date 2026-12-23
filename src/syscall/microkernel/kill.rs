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

//! `sys_kill`: accepts SIGINT, SIGTERM or SIGKILL and allows the kill only
//! for a parent, a foreign supervisor of the target, or a caller holding
//! `ProcessControl` or `Admin`.

use super::errnos::{ERRNO_INVAL, ERRNO_PERM};
use super::kill_rule::{may_kill, KillAsk};
use super::narrow::u32_arg;
use crate::capabilities::Capability;
use crate::process::signal::{SIGINT, SIGKILL, SIGTERM};
use crate::process::{
    current_pid, get_parent_pid, get_process, terminate_current_with_signal, with_process,
    ProcessState,
};

pub fn sys_kill(pid: u64, sig: u64) -> i64 {
    if sig != SIGINT as u64 && sig != SIGTERM as u64 && sig != SIGKILL as u64 {
        return ERRNO_INVAL;
    }
    let Some(target) = u32_arg(pid) else {
        return ERRNO_INVAL;
    };
    let caller = current_pid().unwrap_or(0);
    // Baseline: a process may kill its own children. Beyond that, killing an
    // unrelated pid needs the ProcessControl capability, held only by the
    // process manager, so a compromised app cannot terminate other capsules;
    // and a core service needs Admin (kill_rule.rs).
    let process = crate::process::current_process_id().unwrap_or(0);
    let is_parent = process != 0 && get_parent_pid(target) == Some(process);
    /*
     * A foreign supervisor ends the guests it hosts. A guest thread parent
     * is its group leader, not the supervisor, so without this a guest
     * exit left its threads running, and once the supervisor was gone they
     * ran on with no one to answer their calls.
     */
    let supervises = caller != 0 && crate::process::foreign::supervisor_of(target) == Some(caller);
    let held = |cap: Capability| {
        caller != 0
            && with_process(caller, |pcb| {
                pcb.caps_bits.load(core::sync::atomic::Ordering::Relaxed) & cap.bit() != 0
            })
            .unwrap_or(false)
    };
    // A core service is ended by Admin alone (kill_rule.rs).
    let group = crate::hardware::broker::holder_of(target);
    let ask = KillAsk {
        parent: is_parent,
        supervises,
        control: held(Capability::ProcessControl),
        admin: held(Capability::Admin),
        core: crate::services::registry::owns_core_service(group),
    };
    if !may_kill(ask) {
        return ERRNO_PERM;
    }
    if !pid_alive(target) {
        return 0;
    }
    if current_pid() == Some(target) {
        terminate_current_with_signal(sig as u8);
    }
    crate::process::exit::teardown(target, 128 + sig as i32, true);
    0
}

fn pid_alive(pid: u32) -> bool {
    match get_process(pid) {
        Some(pcb) => {
            !matches!(*pcb.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_))
        }
        None => false,
    }
}

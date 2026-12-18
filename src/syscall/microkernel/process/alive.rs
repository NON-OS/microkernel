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

//! `sys_pid_alive` answers 1 for a pid in the process table that is neither
//! zombie nor terminated, else 0.

pub fn sys_pid_alive(pid: u32) -> i64 {
    if pid == 0 {
        return 0;
    }
    // A program this machine built learns of its own thread group alone
    // (ADR 0006, the proc macro page); a caller with no record, of none.
    if crate::process::current_is_local_build() && !in_own_group(pid) {
        return 0;
    }
    /*
     * A zombie waits in the table until its tables are freed, and read as
     * alive all that while: a launcher that asked found an app that had
     * ended, and handed the next open to it.
     */
    use crate::process::nonos_core::ProcessState;
    match crate::process::get_process_table().find_by_pid(pid) {
        Some(pcb) => match *pcb.state.lock() {
            ProcessState::Zombie(_) | ProcessState::Terminated(_) => 0,
            _ => 1,
        },
        None => 0,
    }
}

/// Whether `pid` is of the thread group of the calling thread.
fn in_own_group(pid: u32) -> bool {
    use core::sync::atomic::Ordering;
    let tgid = |p| crate::process::with_process(p, |r| r.tgid.load(Ordering::Relaxed));
    let own = crate::process::current_pid().and_then(tgid);
    own.is_some() && tgid(pid) == own
}

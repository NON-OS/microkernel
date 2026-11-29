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

//! A native process's threads end with it. `process::exit` ends a whole
//! program, as it does on every platform std runs on: a thread still running
//! after its group leader has gone holds no authority (its capabilities went
//! with the leader), so each of its calls is refused and it dies on a fault,
//! or, if it makes none, runs on with nothing left to serve it.

use alloc::vec::Vec;

use crate::process::core::{Pid, ProcessState, PROCESS_TABLE};

/// End every live thread of `leader`'s group but the leader, with the
/// leader's exit code, by the teardown a kill uses, so a thread on another
/// CPU is sent off it first. The leader is a zombie already, so no member's
/// teardown comes back here.
pub(super) fn end_members(leader: Pid, exit_code: i32) {
    let members: Vec<Pid> = PROCESS_TABLE
        .get_all_processes()
        .into_iter()
        .filter(|p| p.pid != leader && p.thread_group_id() == leader)
        .filter(|p| !matches!(*p.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_)))
        .map(|p| p.pid)
        .collect();
    for member in members {
        super::teardown::teardown(member, exit_code, true);
    }
}

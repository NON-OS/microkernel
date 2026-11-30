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

//! Which developer workbench a process is in.

use super::super::types::Pid;
use super::types::PROCESS_TABLE;

/// The workbench `pid` belongs to, or `None` for a process in none, and for a
/// pid with no live process: the kernel's own context at boot is in none.
pub fn workbench_of(pid: Pid) -> Option<u64> {
    let pcb = PROCESS_TABLE.find_by_pid(pid)?;
    (pcb.workbench != 0).then_some(pcb.workbench)
}

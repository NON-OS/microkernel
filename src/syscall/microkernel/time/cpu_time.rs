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

//! MkCpuTime: the time the calling thread, or its whole process, has run on
//! a CPU, in nanoseconds (`process::core::cpu_time`). It reads only what the
//! caller itself ran, so any valid token may make it.

use super::cpu_time_rule::{answer, whole_group};
use crate::process::core::PROCESS_TABLE;
use crate::syscall::microkernel::errnos::{ERRNO_INVAL, ERRNO_SRCH};

pub fn sys_cpu_time(selector: u64) -> i64 {
    let Some(group) = whole_group(selector) else {
        return ERRNO_INVAL;
    };
    let Some(pid) = crate::process::current_pid() else {
        return ERRNO_SRCH;
    };
    // The slice running now is charged first, so the answer holds it; masked,
    // so no switch lands between the charge and the record it reads.
    crate::arch::run_without_interrupts(crate::process::accounting::cpu_settle);
    PROCESS_TABLE.cpu_ns(pid, group).map_or(ERRNO_SRCH, answer)
}

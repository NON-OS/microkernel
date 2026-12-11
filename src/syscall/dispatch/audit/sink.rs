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

//! `audit_syscall`: records a completed syscall with its time, name, pid,
//! first four arguments and result in the calling the audit ring of CPU.

use core::sync::atomic::Ordering;

use crate::syscall::{SyscallNumber, SyscallResult};

use super::entry::{SyscallAuditEntry, AUDIT_LOG};
use super::name::syscall_name;
use super::stats::SYSCALL_STATS;

pub fn audit_syscall(syscall: SyscallNumber, args: [u64; 4], result: &SyscallResult) {
    let name = syscall_name(syscall);
    let pid = crate::process::current_process().map(|p| p.pid).unwrap_or(0);
    let entry = SyscallAuditEntry {
        timestamp_ms: crate::time::timestamp_millis(),
        syscall_num: syscall as u64,
        syscall_name: name,
        pid,
        result: result.value,
        args,
        success: result.value >= 0,
    };
    // User code runs only on registered CPUs, so the caller has an index.
    if AUDIT_LOG.push(crate::smp::cpu_id(), entry) {
        SYSCALL_STATS.audit_entries.fetch_add(1, Ordering::Relaxed);
    }
}

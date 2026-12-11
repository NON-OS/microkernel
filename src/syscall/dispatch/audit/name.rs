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

//! `syscall_name`: the ABI display name of a `SyscallNumber` for audit
//! records, or `UnknownSyscall`.

use crate::syscall::{abi, SyscallNumber};

// Display name for an audit log entry. Kept in lockstep with the
// `SyscallNumber` enum; the compiler enforces exhaustive coverage.
pub(super) fn syscall_name(syscall: SyscallNumber) -> &'static str {
    match abi::lookup_name(syscall as u64) {
        Some(name) => name,
        None => "UnknownSyscall",
    }
}

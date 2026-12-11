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

//! `MkThreadRedirect` where it is not delivered yet: riscv64 has no guest
//! register layer to take the context of a tick with, and aarch64 waits on the
//! SME work adr/0002-thread-redirect.md names. The call is refused with
//! ENOSYS and there is nothing to forget.

pub fn sys_thread_redirect(_op: u64, _a1: u64, _a2: u64) -> i64 {
    crate::syscall::microkernel::errnos::ERRNO_NOSYS
}

pub fn forget_thread(_tid: u32) {}

pub fn forget_process(_group: u32) {}

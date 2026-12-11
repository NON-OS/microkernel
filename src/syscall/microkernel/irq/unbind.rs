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

//! `sys_irq_unbind`: releases an IRQ grant through the hardware broker for
//! its holder, mapping broker errors to errnos.

use crate::hardware::broker::IrqError;
use crate::process::current_pid;
use crate::syscall::microkernel::errnos::{ERRNO_INVAL, ERRNO_NODEV, ERRNO_PERM};

pub fn sys_irq_unbind(grant_id: u64) -> i64 {
    let pid = match current_pid() {
        Some(p) => p,
        None => return ERRNO_PERM,
    };
    let pid = crate::hardware::broker::holder_of(pid);
    match crate::hardware::broker::irq_unmap_grant(pid, grant_id) {
        Ok(()) => 0,
        Err(IrqError::NotHolder) => ERRNO_PERM,
        Err(IrqError::UnknownGrant) => ERRNO_INVAL,
        Err(IrqError::PlatformError) => ERRNO_NODEV,
    }
}

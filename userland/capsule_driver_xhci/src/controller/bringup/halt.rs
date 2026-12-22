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

//! The controller halted: RUN cleared and HCH waited for, within a second.

use nonos_libc::Deadline;

use crate::constants::{USBCMD_RUN, USBSTS_HCH};
use crate::error::{XhciError, XhciResult};
use crate::regs::op::{usbcmd_read, usbcmd_write, usbsts_read};

const HALT_TIMEOUT_MS: u64 = 1_000;

pub fn halt(op_base: u64) -> XhciResult<()> {
    let cur = usbcmd_read(op_base);
    if cur & USBCMD_RUN != 0 {
        usbcmd_write(op_base, cur & !USBCMD_RUN);
    }
    let deadline = Deadline::after_ms(HALT_TIMEOUT_MS);
    loop {
        if usbsts_read(op_base) & USBSTS_HCH != 0 {
            return Ok(());
        }
        if deadline.expired() {
            return Err(XhciError::HaltTimeout);
        }
        core::hint::spin_loop();
    }
}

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

//! The controller started: RUN set with interrupts on.

use crate::constants::{USBCMD_INTE, USBCMD_RUN, USBSTS_HSE};
use crate::regs::op::{usbcmd_read, usbcmd_write, usbsts_clear, usbsts_read};
/// Set RUN, with interrupts on. A Host System Error still shown is
/// acknowledged first; one written when none is shown would, in a window
/// that is only memory, read back as the error itself.
pub fn start(op_base: u64) {
    if usbsts_read(op_base) & USBSTS_HSE != 0 {
        usbsts_clear(op_base, USBSTS_HSE);
    }
    let cur = usbcmd_read(op_base);
    usbcmd_write(op_base, cur | USBCMD_RUN | USBCMD_INTE);
}

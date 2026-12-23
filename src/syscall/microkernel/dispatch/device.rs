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

//! Device syscall routing: device list, claim and release, the boot
//! framebuffer query and the Apple HID read, mapped to their handlers.

use super::args::Args;
use crate::syscall::microkernel::apple_hid_read::sys_apple_hid_read;
use crate::syscall::microkernel::boot_framebuffer::sys_boot_framebuffer;
use crate::syscall::microkernel::device::{sys_device_claim, sys_device_list, sys_device_release};
use crate::syscall::microkernel::errnos::ERRNO_INVAL;
use crate::syscall::microkernel::narrow::u32_arg;
use crate::syscall::microkernel::numbers::*;
use crate::syscall::microkernel::workbench_consent::band::sys_consent_band;

pub(super) fn handle(nr: u64, a: Args) -> Option<i64> {
    Some(match nr {
        SYS_DEVICE_LIST => match u32_arg(a.a0) {
            Some(class) => sys_device_list(class, a.a1, a.a2),
            None => ERRNO_INVAL,
        },
        SYS_DEVICE_CLAIM => sys_device_claim(a.a0),
        SYS_DEVICE_RELEASE => sys_device_release(a.a0),
        SYS_BOOT_FRAMEBUFFER => sys_boot_framebuffer(a.a0, a.a1, a.a2),
        SYS_APPLE_HID_READ => sys_apple_hid_read(a.a0, a.a1),
        SYS_CONSENT_BAND => sys_consent_band(a.a0, a.a1, a.a2, a.a3, a.a4),
        _ => return None,
    })
}

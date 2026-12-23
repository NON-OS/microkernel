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
//! The HID relay of an Apple silicon machine, asked of the platform: only
//! aarch64 has one, and there only while MTP is up.

extern crate alloc;
use alloc::vec::Vec;

/// Whether there is a relay to read now.
pub(crate) fn apple_hid_open() -> bool {
    #[cfg(target_arch = "aarch64")]
    return crate::arch::aarch64::apple::hid_take::open();
    #[cfg(not(target_arch = "aarch64"))]
    false
}

/// The oldest record when it fits `room`, or the errno of the call.
pub(crate) fn apple_hid_take(room: usize) -> Result<Vec<u8>, i64> {
    #[cfg(target_arch = "aarch64")]
    return crate::arch::aarch64::apple::hid_take::take(room);
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = room;
        Err(crate::syscall::microkernel::errnos::ERRNO_NODEV)
    }
}

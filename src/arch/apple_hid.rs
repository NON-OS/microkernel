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

// The driver of it is of no use to any other kernel, and none carries it.
#[cfg(all(feature = "nonos-capsule-driver-apple-hid", not(target_arch = "aarch64")))]
compile_error!("nonos-capsule-driver-apple-hid is for an aarch64 kernel alone");

/// Whether the machine described MTP, the coprocessor in front of the
/// keyboard: where it did not, its driver is not started.
#[cfg(all(feature = "nonos-capsule-driver-apple-hid", target_arch = "aarch64"))]
pub(crate) fn apple_hid_described() -> bool {
    matches!(crate::arch::aarch64::apple::mtp::described(), Some(Ok(Some(_))))
}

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

/// From the loop of init, in a kernel that carries the driver of the
/// keyboard: MTP woken, then stepped.
#[cfg(all(feature = "nonos-capsule-driver-apple-hid", target_arch = "aarch64"))]
pub(crate) fn apple_hid_from_init() {
    crate::arch::aarch64::apple::mtp::step();
}

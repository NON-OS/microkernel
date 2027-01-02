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

//! What the boot census says of the built-in keyboard of an Apple machine.

/// The built-in keyboard of an Apple machine in a kernel that drives it: Ok
/// once it is enabled, else what it waits for. None on any other machine.
pub(crate) fn apple_keyboard() -> Option<Result<(), &'static str>> {
    #[cfg(all(feature = "nonos-capsule-driver-apple-hid", target_arch = "aarch64"))]
    {
        use crate::arch::aarch64::apple::mtp::{
            described, keyboard_waits_for, left_out, unread, DRIVER_ENDED, DRIVER_UNREAD,
        };
        use crate::hardware::apple_hid_capsule::shared_state;
        use crate::userspace::init::gave_up;
        if left_out().is_some() || !matches!(described(), None | Some(Ok(None))) {
            let ended = || gave_up(shared_state).then_some(DRIVER_ENDED);
            let waits = || unread().then_some(DRIVER_UNREAD);
            let why = keyboard_waits_for().or_else(ended).or_else(waits);
            return Some(why.map_or(Ok(()), Err));
        }
    }
    None
}

/// Whether the machine has that keyboard and the kernel carries no driver of it.
pub(crate) fn apple_keyboard_undriven() -> bool {
    #[cfg(all(not(feature = "nonos-capsule-driver-apple-hid"), target_arch = "aarch64"))]
    {
        use crate::arch::aarch64::apple::mtp::{described, left_out};
        left_out().is_some() || !matches!(described(), None | Some(Ok(None)))
    }
    #[cfg(any(feature = "nonos-capsule-driver-apple-hid", not(target_arch = "aarch64")))]
    false
}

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

//! Keep a refusal on screen long enough to read: until a key is pressed, or
//! 30 s pass. The refusal is already final; this only delays the restart that
//! follows, and never waits without boot services.

use uefi::proto::console::text::Input;
use uefi::table::boot::BootServices;

use crate::log::get_boot_services;

/// How long a refusal is held before the restart, in seconds.
pub const HOLD_S: u32 = 30;
const TICK_US: usize = 100_000;

/// Hold the screen, `draw` given the seconds left as each begins.
pub fn hold(draw: impl Fn(u32)) {
    let ptr = get_boot_services();
    if ptr.is_null() {
        return;
    }
    // SAFETY: the logger keeps the boot services table of the firmware, non-null
    // (checked above) and valid until ExitBootServices, which has not run
    // while a refusal screen is held.
    let bs: &BootServices = unsafe { &*ptr };
    for tick in 0..HOLD_S * 10 {
        if tick % 10 == 0 {
            draw(HOLD_S - tick / 10);
        }
        if key_pressed(bs) {
            return;
        }
        bs.stall(TICK_US);
    }
}

fn key_pressed(bs: &BootServices) -> bool {
    let Ok(handle) = bs.get_handle_for_protocol::<Input>() else {
        return false;
    };
    let Ok(mut input) = bs.open_protocol_exclusive::<Input>(handle) else {
        return false;
    };
    matches!(input.read_key(), Ok(Some(_)))
}

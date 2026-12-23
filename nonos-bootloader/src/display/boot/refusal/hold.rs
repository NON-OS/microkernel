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

pub use crate::boot::util::HOLD_S;

use crate::boot::util::reason_was_shown;
use crate::display::boot::ledger::clock::Watch;
use crate::log::get_boot_services;

/// How long it rests between two looks at the keyboard.
const REST_MS: u32 = 100;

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
    let (mut watch, mut passed, mut shown) = (Watch::start(), 0, None);
    while passed < HOLD_S * 1000 {
        let left = HOLD_S - passed / 1000;
        if shown != Some(left) {
            draw(left);
            shown = Some(left);
        }
        if key_pressed(bs) {
            break;
        }
        bs.stall(REST_MS as usize * 1000);
        passed += watch.more(REST_MS);
    }
    reason_was_shown();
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

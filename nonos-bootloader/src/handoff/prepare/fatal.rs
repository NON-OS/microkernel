// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use crate::boot::util::fatal_reset;
use crate::display::show_error_screen;
use uefi::prelude::*;

/// Stop the boot over the hand-off: `reason` is for the person at the machine.
pub fn fatal_handoff(st: &SystemTable<Boot>, reason: &str) -> ! {
    show_error_screen(reason.as_bytes());
    // SAFETY: boot services run until the restart this ends in, and nothing
    // else uses the table meanwhile: the caller never runs again.
    let mut st = unsafe { st.unsafe_clone() };
    fatal_reset(&mut st, reason)
}

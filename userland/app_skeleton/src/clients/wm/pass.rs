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

//! OP_FOCUS_PASS: an app that holds keyboard focus says the open it is about
//! to ask the desktop shell for (a launch, an open-with) is that of the person, so
//! the app that open brings up may take focus once. The window manager takes
//! it only from the focus holder; from any other app it is refused, and the
//! open then comes up without the keys.

use crate::discover::lookup_service;
use crate::wire::{call_status, NWMP_MAGIC};

const OP: u16 = 0x0014;

/// Pass the input of the person on, right before asking the shell for an open.
/// False when the window manager is not there or this app does not hold focus.
pub fn focus_pass() -> bool {
    let Some(wm) = lookup_service(b"wm") else { return false };
    matches!(call_status(wm.port, NWMP_MAGIC, OP, 1, &[]), Ok(0))
}

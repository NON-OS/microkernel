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

//! OP_FOCUS_HAND: an app that holds keyboard focus sends the keys on to
//! another running process, named by its pid, whose window then comes to the
//! front focused: a program sending the person to Files to pick a file. The
//! window manager takes it only from the focus holder.

use crate::discover::lookup_service;
use crate::wire::{call_status, NWMP_MAGIC};

const OP: u16 = 0x0016;

/// Hand the keys to `pid`. False when the window manager is not there,
/// this app does not hold focus, or `pid` is not a running process.
pub fn focus_hand(pid: u32) -> bool {
    let Some(wm) = lookup_service(b"wm") else { return false };
    matches!(call_status(wm.port, NWMP_MAGIC, OP, 1, &pid.to_le_bytes()), Ok(0))
}

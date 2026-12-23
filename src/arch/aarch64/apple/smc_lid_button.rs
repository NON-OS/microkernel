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

//! The state of the lid and the power button from their keys, MSLD and bHLD
//! (AsahiLinux/linux at 8488d50bbc52, drivers/input/misc/macsmc-input.c).
//! Pure.

use super::smc_value::Value;

/// Whether the lid is closed, from `Key::Lid`.
pub fn lid_closed(got: Option<Value>) -> Option<bool> {
    match got {
        Some(Value::U8(v)) => Some(v != 0),
        _ => None,
    }
}

/// Whether the power button is down, from `Key::PowerButton`.
pub fn power_down(got: Option<Value>) -> Option<bool> {
    match got {
        Some(Value::U32(v)) => Some(v & 1 != 0),
        _ => None,
    }
}

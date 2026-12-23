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

//! The firmware entry apart from the programs, by the rule About lists them
//! with.

use crate::firmware::is_firmware;

/// When it was taken, which is what makes it worth trusting.
pub const FIRMWARE_WHEN: &[u8] = b"measured before any _INI";

/// The entries that are running programs, in the order given.
pub fn programs<T>(list: &[T], pid: impl Fn(&T) -> u32) -> impl Iterator<Item = &T> {
    list.iter().filter(move |e| !is_firmware(pid(e)))
}

/// The firmware entry, if the registry lists one.
pub fn firmware<T>(list: &[T], pid: impl Fn(&T) -> u32) -> Option<&T> {
    list.iter().find(|e| is_firmware(pid(e)))
}

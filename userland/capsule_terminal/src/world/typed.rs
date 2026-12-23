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

//! Which keys typed in the world are meant for the shell. The world walks
//! on the arrows and W A S D and acts on E; any other printable key, with
//! neither Ctrl nor Alt held, is a command being typed, so the shell is
//! brought in front at once and the key goes to its line.

use nonos_app_skeleton::{MOD_ALT, MOD_CTRL};

/// The letters the world keeps for itself, in either case (`held::bit`, `act`).
pub const WORLD_LETTERS: [char; 5] = ['w', 'a', 's', 'd', 'e'];

/// The rule, pure: `code` and `flags` of a key going down.
pub fn for_the_shell(code: u32, flags: u16) -> bool {
    if flags & (MOD_CTRL | MOD_ALT) != 0 {
        return false;
    }
    match char::from_u32(code) {
        Some(c) if c.is_ascii_graphic() => !WORLD_LETTERS.contains(&c.to_ascii_lowercase()),
        _ => false,
    }
}

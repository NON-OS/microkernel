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
//! Whether the street is shaded while the Terminal window is behind another.
//! Pure, so host proofs mount this file as it is.
//!
//! The street is shaded on every tick, a few dozen times a second, and on a
//! machine with one slow processor that work alone keeps the window a
//! person opens over it from drawing, and keys from reaching it. So the
//! street rests while another window is in front, holding its last frame,
//! and wakes when the Terminal is in front again. A step through the door
//! still ends, so the console is in front when the person comes back.

/// Whether a tick shades the street: the world is in front of the shell,
/// and either the window is in front or a step through the door is moving.
pub fn shades(on: bool, focused: bool, door_moving: bool) -> bool {
    on && (focused || door_moving)
}

/// The line when the street starts or stops resting, and why.
pub fn said(focused: bool) -> &'static str {
    if focused {
        "[WORLD] awake: the Terminal is in front again\n"
    } else {
        "[WORLD] resting: another window is in front, so it draws first\n"
    }
}

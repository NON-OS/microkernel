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

//! The state of one keyboard interface: the keys its last report held, its
//! modifiers and lock, and the key it repeats.

/// One keyboard interface's state: the keys its last report held, its
/// modifiers and lock, and the key it repeats. A key event is posted to the
/// kernel input ring and not kept: nothing here outlives the key it is for.
#[derive(Default)]
pub struct Keyboard {
    pub(in crate::hid::keyboard) prev: [u8; 6],
    pub(in crate::hid::keyboard) modifiers: u8,
    pub(in crate::hid::keyboard) caps_lock: bool,
    // The code each held key went down with, so its release carries it.
    pub(in crate::hid::keyboard) held: nonos_keymap::HeldKeys,
    // The held key the driver repeats, which a USB keyboard does not.
    pub(in crate::hid::keyboard) repeat: super::repeat::KeyRepeat,
}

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

//! One key going down or up: Caps Lock toggled, the key resolved under the
//! modifiers held, posted, and its repeat started or ended.

use super::super::{key_event::KeyEvent, keymap, post_failures, post_key};
use super::types::Keyboard;

impl Keyboard {
    pub(in crate::hid::keyboard) fn push_key(&mut self, scancode: u8, pressed: bool) {
        if pressed && keymap::is_caps_lock(scancode) {
            self.caps_lock = !self.caps_lock;
        }
        // Ctrl+Alt+Space cycles the keyboard layout inside the driver and
        // is consumed here; no app has a use for that chord as input.
        if pressed && scancode == 0x2c && self.modifiers & 0x11 != 0 && self.modifiers & 0x04 != 0 {
            let _ = super::super::active::cycle();
            // Held with no code: its release posts nothing either.
            let _ = self.held.press(u32::from(scancode), 0);
            self.repeat.release(scancode);
            return;
        }
        if pressed {
            self.repeat.press(scancode);
        } else {
            self.repeat.release(scancode);
        }
        self.post(scancode, pressed);
    }

    // Post one key event, a press or its repeat or a release. It is not
    // kept: the kernel input ring is its one reader.
    pub(in crate::hid::keyboard) fn post(&mut self, scancode: u8, pressed: bool) {
        let ascii =
            if pressed { keymap::ascii(scancode, self.modifiers, self.caps_lock) } else { 0 };
        let event =
            KeyEvent { scancode, ascii, modifiers: self.modifiers, pressed, caps: self.caps_lock };
        // Wired: nothing added to the flags.
        post_failures::count_key(post_key::publish(event, &mut self.held, 0));
    }
}

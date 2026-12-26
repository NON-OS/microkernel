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

//! The boot splash holds the keyboard while it covers the screen. Setup,
//! the installer and the desktop ask for the keyboard once their scene is
//! placed, and that ask takes it from the splash, the one holder that steps
//! aside for it: any other holder keeps its grab, and no other asker takes
//! the splash's. The splash sees its next ask refused and steps aside.

use super::request::KEYBOARD_BITS;
use super::GrabTable;

impl GrabTable {
    /// As `request`, for `pid`; when `pid` is a taker asking for the
    /// keyboard and `splash` (the boot splash, if it runs) holds it, the
    /// splash's grab is let go first.
    pub fn request_taking(
        &mut self,
        pid: u32,
        kind_mask: u32,
        splash: Option<u32>,
        taker: bool,
    ) -> bool {
        let held_by_splash =
            splash.filter(|&s| s != 0 && s != pid).is_some_and(|s| self.keyboard.holder_pid == s);
        if taker && kind_mask & KEYBOARD_BITS != 0 && held_by_splash {
            self.release(self.keyboard.holder_pid);
        }
        self.request(pid, kind_mask)
    }
}

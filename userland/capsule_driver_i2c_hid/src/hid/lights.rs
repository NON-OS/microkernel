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

//! The Caps Lock light of a keyboard read through the shared key code: the
//! lock it toggled, and the output report its descriptor lays out to show it
//! (nonos_hid_decode's leds), report ID first when it uses report IDs.

use nonos_hid_decode::report::LEDS_REPORT_MAX;

use crate::keys::Interface;

impl Interface {
    /// Whether Caps Lock is on.
    pub fn caps(&self) -> bool {
        self.keys.caps_lock
    }

    /// The output report that shows the lock on the light, its bytes and
    /// how many; None when the descriptor declares no Caps Lock light.
    pub fn light_report(&self) -> Option<([u8; LEDS_REPORT_MAX], usize)> {
        self.layout.leds?.report(self.layout.ids, self.keys.caps_lock)
    }
}

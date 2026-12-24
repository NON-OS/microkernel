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

//! The window losing the keyboard: the Wi-Fi passphrase field closes and
//! what was typed in it is wiped, as when the Wi-Fi page is left.

use crate::settings::state::wifi::pass::clear_passphrase;
use crate::settings::state::State;

/// The window gained (true) or lost the keyboard.
pub fn on_focus(state: &mut State, focused: bool) {
    if !focused {
        clear_passphrase(state);
    }
}

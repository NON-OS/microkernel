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

//! The network the arrows land on, on serial as a screen reader would say
//! it: `[SETTINGS] Wi-Fi: Home, Secured, strong signal, connected`. NONOS
//! has no screen reader yet; this line is the words one is to be given.

use nonos_app_skeleton::log_line::{say as log, Line};

use crate::settings::state::State;
use crate::settings::ui::net_lines::spoken;
use crate::settings::ui::valbuf::ValBuf;

/// Says the network under the cursor, when the cursor is on one.
pub(super) fn say_network(state: &State) {
    if state.wifi_cursor >= state.wifi_network_count {
        return;
    }
    let mut words = ValBuf::new();
    spoken(state, state.wifi_cursor, &mut words);
    let line = Line::new(b"SETTINGS").text(b"Wi-Fi: ");
    let _ = log(&line.text(words.as_str().as_bytes()));
}

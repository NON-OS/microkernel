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

//! The pages that keep their own keys rather than walking the settings
//! rows: Wi-Fi's networks, and Bluetooth's devices and passkey. On them, and
//! on a page with at most one field, where the cursor has nowhere to go,
//! the page keys scroll the page.

use crate::settings::schema::field_count;

use nonos_app_skeleton::EventOutcome;

use crate::settings::section::Section;
use crate::settings::state::State;

use super::on_event_bt::on_event_bt;
use super::on_event_wifi::on_event_wifi;
use super::page_key::page_key;

pub(super) fn on_section_key(state: &mut State, code: u32) -> Option<EventOutcome> {
    let own = matches!(state.section, Section::Wifi | Section::Bluetooth);
    if (own || field_count(state.section) <= 1) && !state.wifi_pass.active {
        if let Some(out) = page_key(state, code) {
            return Some(out);
        }
    }
    let out = match state.section {
        Section::Wifi => on_event_wifi(state, code),
        Section::Bluetooth => on_event_bt(state, code),
        _ => return None,
    };
    if own {
        show_list_cursor(state);
    }
    Some(out)
}

/// The network or device the arrows walk to is scrolled into view, as the
/// rows of other pages are.
fn show_list_cursor(state: &mut State) {
    use crate::settings::state::view_h;
    use crate::settings::ui::scroll::show_rect;
    use crate::settings::ui::walk::{walk, Item};
    let (nets, bt) = (state.wifi_network_count, state.bt.cursor);
    let wifi = state.wifi_cursor;
    let mut at = None;
    walk(state, |y, h, item| {
        let hit = match item {
            Item::Network(i) => i == wifi,
            Item::Saved(j) => wifi >= nets && j == wifi - nets,
            Item::BtDevice(i) => i == bt,
            _ => false,
        };
        if hit {
            at = Some((y, h));
        }
    });
    let Some((y, h)) = at else { return };
    let i = state.section.index();
    state.scroll_px[i] = show_rect(state, state.scroll_px[i], view_h(state), y, h);
}

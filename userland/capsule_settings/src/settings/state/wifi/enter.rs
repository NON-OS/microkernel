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

use super::super::model::State;
use super::saved::refresh_saved;
use super::status::refresh_wifi_status;
use crate::settings::ui::live_no_driver::no_driver;
use crate::settings::ui::valbuf::ValBuf;
use crate::wifi::scan_adapters;
use nonos_app_skeleton::log_line::{say, Line};

/// Re-enumerate the wireless adapters into the WiFi panel state.
pub fn refresh_wifi(state: &mut State) {
    state.wifi_adapter_count = scan_adapters(&mut state.wifi_adapters);
}

/// Switch to the Wi-Fi tab and enumerate adapters. Does not scan here: a scan is a
/// blocking request to the driver, and running it on tab entry would freeze the
/// whole app if the driver were slow to answer. The user starts a scan with Enter,
/// which keeps the app responsive while navigating. Leaves editing behind, like
/// selecting any other section.
pub fn enter_wifi(state: &mut State) {
    state.editing = false;
    refresh_wifi(state);
    refresh_wifi_status(state);
    refresh_saved(state);
    let rows = state.wifi_network_count + state.wifi.saved_count;
    state.wifi_cursor = super::cursor::kept_in(state.wifi_cursor, rows);
    say_no_driver(state);
}

/// With no Wi-Fi driver answering, the line the page shows for it goes to
/// serial once each time the page opens, `[SETTINGS] Wi-Fi: No Wi-Fi
/// hardware found` for one, so a boot check sees what this machine lacks.
fn say_no_driver(state: &State) {
    if state.wifi.driver.is_some() {
        return;
    }
    let mut b = ValBuf::new();
    no_driver(&mut b, state);
    let _ = say(&Line::new(b"SETTINGS").text(b"Wi-Fi: ").text(b.as_str().as_bytes()));
}

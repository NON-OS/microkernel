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

//! The driver's answer put on the panel: a scan's networks, strongest first,
//! with the cursor kept on the list; or a join's result, and the saved list
//! and status refreshed after it.

use super::super::model::{State, WifiConnect, WifiScan};
use super::landed::{landed, Landed};
use super::saved::refresh_saved;
use super::status::refresh_wifi_status;
use super::worker_msg::Answer;
use crate::settings::ui::live_wifi::failed_line;
use nonos_app_skeleton::log_line::{say, Line};

/// Put the driver's answer on the panel.
pub(super) fn apply(state: &mut State, answer: Answer) {
    match answer {
        Answer::Scanned { nets, count, outcome, stats } => {
            let count = count.min(state.wifi_networks.len());
            state.wifi_networks[..count].copy_from_slice(&nets[..count]);
            state.wifi_network_count = count;
            // Saved first, then the strongest (order.rs).
            super::order::order(state);
            state.wifi_scan = WifiScan::Done(outcome);
            state.wifi_diag.stats = stats;
            if state.wifi_cursor >= count {
                state.wifi_cursor = count.saturating_sub(1);
            }
        }
        Answer::Joined { result, kept, dropped } => {
            let landed = landed(result.code, super::radio::radio_on(state));
            if landed == Landed::LeftOff {
                if let Some(driver) = state.wifi.driver {
                    driver.disconnect();
                }
            }
            state.wifi.forget_rejoin();
            state.wifi.join_out_ms = None;
            let joined = landed == Landed::Joined;
            state.wifi.joined_ms = if joined { Some(nonos_libc::mk_uptime_ms()) } else { None };
            if joined {
                // A lease read before this join is not this network's: ask
                // net_core afresh on the next poll.
                state.wifi_diag.net = crate::wifi::NetStatus::Unbound { port: 0 };
                state.wifi_diag.net_polled_ms = None;
            }
            state.wifi_connect = match landed {
                Landed::Joined => WifiConnect::Connected,
                Landed::LeftOff => WifiConnect::Idle,
                Landed::Failed => WifiConnect::Failed(result),
            };
            say_failed(state);
            if let Some(said) = kept {
                state.wifi.notice = Some(said);
                state.wifi.dropped = dropped;
                refresh_saved(state);
            }
            refresh_wifi_status(state);
        }
    }
}

/// A failed join says on serial the line the page shows for it, once,
/// `[SETTINGS] Wi-Fi: not joined: <line>`, so a boot check on a real
/// machine can read why. The network's name stays off serial.
fn say_failed(state: &State) {
    if let WifiConnect::Failed(r) = state.wifi_connect {
        let line = failed_line(&r).as_bytes();
        let _ = say(&Line::new(b"SETTINGS").text(b"Wi-Fi: not joined: ").text(line));
    }
}

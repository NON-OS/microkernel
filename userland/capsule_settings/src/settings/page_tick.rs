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

//! What a tick does for the page that is open. The Wi-Fi and Network pages
//! re-poll net_core, so a lease that binds a few seconds after connecting
//! shows its address without another scan. The Bluetooth page asks
//! driver.bt_usb0 again, which sends nothing unprompted (decision 7 of
//! letter E-25), so a question pairing asks is seen only by asking. The
//! General page reads the battery again, so a battery running down is not
//! left showing the charge it had when the page opened. The Appearance
//! page reads the displays' brightness again, which the keys change.

use crate::bluetooth::{panel::poll_ms, poll};
use crate::wifi::{DataPath, DriverStage, NetStatus};
use nonos_libc::mk_uptime_ms;
use nonos_wifi_client::{Driver, Link, StopWhy};

use super::section::Section;
use super::state::absent::Absent;
use super::state::wifi::status::refresh_wifi_status;
use super::state::State;
use super::tick_view::reread;

/// Whether the page changed and wants painting: the Wi-Fi, Network,
/// Appearance and Security pages when what they show came back different
/// (tick_view.rs).
/// The Bluetooth page is painted each poll, since its pairing panel counts
/// its window down.
pub fn page_tick(state: &mut State) -> bool {
    // Asked while the line is up alone: the first change anywhere ends it.
    let ended = state.kept_refused && super::ipc::kept_refused::reread(state);
    ended | page(state)
}

fn page(state: &mut State) -> bool {
    match state.section {
        // The Network page asks for the lease each second, an Ethernet
        // one too; the Wi-Fi page with no driver looks less and less often.
        Section::Network => {
            let was = super::ui::spoken::connection_line(state);
            let changed = reread(state, wifi_shown, refresh_wifi_status);
            let now = super::ui::spoken::connection_line(state);
            if now != was {
                super::ui::spoken::say_all(&[now]);
            }
            changed
        }
        Section::Wifi => {
            let now = mk_uptime_ms();
            if !state.wifi_absent.due(now) {
                return false;
            }
            let changed = reread(state, wifi_shown, refresh_wifi_status);
            seen(&mut state.wifi_absent, state.wifi.driver.is_some(), now);
            changed
        }
        Section::Bluetooth => {
            let now = mk_uptime_ms();
            if !state.bt_absent.due(now) {
                return false;
            }
            poll(&mut state.bt, false);
            seen(&mut state.bt_absent, !state.bt.nothing_there(), now);
            true
        }
        // Until one is set: the shell's prompt may set it while this page
        // is open. Once set it stays set.
        // The kernel's stored word, one call: a page left open follows the
        // charge down, and says so on serial when the row changes.
        Section::General => {
            let changed = reread(state, |s| s.battery, |s| s.battery = battery_now());
            if changed {
                super::state::power_say::say_battery(state.battery);
            }
            changed
        }
        // The brightness keys move a panel while the page is open; the row
        // follows a tick later, one call, painted only when a level moved.
        Section::Appearance => {
            reread(state, |s| s.screens.levels, super::screens::read::levels_now)
        }
        Section::Security if state.lock_set != Some(true) => {
            reread(state, |s| s.lock_set, |s| s.lock_set = super::actions::lock_set())
        }
        _ => false,
    }
}

fn battery_now() -> super::state::power::Battery {
    super::state::power::battery(nonos_libc::mk_battery_state())
}

/// A look at `now_ms` found the hardware, or did not.
pub fn seen(a: &mut Absent, there: bool, now_ms: i64) {
    if there {
        a.found();
    } else {
        a.missed(now_ms);
    }
}

/// What the Wi-Fi and Network pages show of what a tick re-reads: the
/// driver, its stage and why it stopped, the link, whether a network can be
/// kept, the data path, the lease and the station. Not when the lease was
/// last asked, which changes every second and is not drawn.
type WifiShown = (
    Option<Driver>,
    Option<DriverStage>,
    Option<StopWhy>,
    Option<Link>,
    (bool, bool),
    Option<DataPath>,
    NetStatus,
    (Option<u32>, Option<crate::settings::state::wifi::join_step::JoinStep>),
);

fn wifi_shown(s: &State) -> WifiShown {
    let (w, d) = (&s.wifi, &s.wifi_diag);
    let step = crate::settings::ui::live_wifi::now_step(s);
    (w.driver, d.stage, d.stop, w.link, (w.keeps, w.remember), d.datapath, d.net, (d.station, step))
}

pub fn page_tick_ms(state: &State) -> i64 {
    match state.section {
        Section::Bluetooth => poll_ms(&state.bt),
        _ => 1000,
    }
}

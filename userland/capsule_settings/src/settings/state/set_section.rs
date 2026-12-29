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

use crate::settings::section::Section;

use super::audio_output_probe::probe_audio_output;
use super::machine_key_probe::probe_machine_key;
use super::model::State;
use super::nym_cover_probe::probe_nym_cover;
use super::track_scroll::track_scroll;
use super::wifi::enter::enter_wifi;
use super::wifi::pass::clear_passphrase;

/// Select a section. Entering Wi-Fi or Network enumerates adapters and re-reads
/// net_core, so both pages show the link as it is; neither scans, because a scan
/// blocks on the driver and would freeze the panel on navigation.
pub fn set_section(state: &mut State, section: Section) {
    // A passphrase typed for a network is wiped once the Wi-Fi page is
    // left, as on Escape: it is not kept for a join never asked for.
    if section != Section::Wifi {
        clear_passphrase(state);
    }
    state.wifi_diag.sign_in_open &= section == Section::Network;
    state.section = section;
    state.editing = false;
    if matches!(section, Section::Wifi | Section::Network) {
        state.wifi_absent.found();
        enter_wifi(state);
    }
    // Asked each time the Network page opens: the cover profile net.nym runs
    // and what it lets through, beside the default route, and whether the
    // clock can judge a certificate.
    if section == Section::Network {
        state.nym_cover = probe_nym_cover();
        state.clock = super::clock_probe::probe_clock();
        crate::settings::ui::spoken::say_all(&crate::settings::ui::spoken::page_lines(state));
    }
    // Asked in full each time the page opens: every destination this
    // machine has sent to since boot, and the lease, so each is named
    // against the router and name server it holds.
    if section == Section::Privacy {
        state.sent = super::sent_probe::probe_sent();
        state.wifi_diag.net = crate::wifi::net_status();
    }
    // Asked each time the page opens, so the row is what the TPM says now.
    if section == Section::Security {
        state.machine_key = probe_machine_key();
        state.lock_set = crate::settings::actions::lock_set();
        state.ask_marked = crate::settings::actions::ask_marked();
    }
    // Asked each time the page opens, so the row says whether this machine
    // can play sound, and why not, as things are now.
    // Asked each time the page opens, so the Power card's battery row, and
    // the battery saving rows of Wi-Fi and Bluetooth, are the reading now.
    if matches!(section, Section::General | Section::Wifi | Section::Bluetooth) {
        state.battery = super::power::battery(nonos_libc::mk_battery_state());
        if section == Section::General {
            super::power_say::say(state.battery);
        }
    }
    if section == Section::Sound {
        state.audio_output = probe_audio_output();
    }
    // Asked each time the page opens, so its rows say what the display does.
    if section == Section::Accessibility {
        crate::settings::access::page::read(state);
    }
    if section == Section::Appearance {
        crate::settings::screens::read::read(state);
    }
    // Asked in full each time the page opens; the tick keeps it current.
    if section == Section::Bluetooth {
        state.bt_absent.found();
        crate::bluetooth::poll(&mut state.bt, true);
    }
    track_scroll(state);
}

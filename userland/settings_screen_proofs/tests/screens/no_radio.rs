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
//! A machine with no Wi-Fi and no Bluetooth: each page says so in words and
//! asks nothing of a driver. On Wi-Fi, Enter queues no scan, so the page
//! never shows "Scanning...", and says "No Wi-Fi hardware found", or that
//! no driver runs for the chip the bus lists. On Bluetooth, a driver with
//! no controller reads "No Bluetooth hardware found" and S and P ask it
//! nothing, and its badge reads None; with no driver at all the page says
//! Bluetooth is not running.
//! Its goldens hold both pages with nothing there.

use nonos_bt_proto::{Health, VERSION};
use settings_screen_proofs::bluetooth::panel::key::BtKey;
use settings_screen_proofs::bluetooth::panel::{act, Reach, Step};
use settings_screen_proofs::settings::schema::rows::{BtLive, Live};
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::wifi::pending::Pending;
use settings_screen_proofs::settings::state::wifi::refusal::{NO_DRIVER, NO_HARDWARE};
use settings_screen_proofs::settings::state::wifi::scan::run_wifi_scan;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::live_bt::{bt, bt_pill, NONE_HERE};
use settings_screen_proofs::settings::ui::live_value::resolve;
use settings_screen_proofs::settings::ui::valbuf::ValBuf;

use crate::golden::check;
use crate::power::{general, shot};

/// The Wi-Fi page on a machine whose bus lists `adapters` wireless chips and
/// where no Wi-Fi driver answers.
fn wifi(adapters: usize) -> State {
    let mut s = general(1);
    s.section = Section::Wifi;
    s.wifi_adapter_count = adapters;
    s.wifi.driver = None;
    s
}

fn row(s: &State, live: Live) -> String {
    String::from(resolve(s, live).0.as_str())
}

/// Enter asks no scan: nothing pending, no list, and the reason said.
fn enter_asks_nothing(adapters: usize, said: &str) -> State {
    let mut s = wifi(adapters);
    run_wifi_scan(&mut s);
    assert_eq!(s.wifi.pending, Pending::Idle, "no scan queued, so no Scanning...");
    assert_eq!(s.wifi_network_count, 0);
    assert_eq!(s.wifi.notice, Some(said));
    assert_eq!(row(&s, Live::WifiJoin), said, "the Last join row says why");
    s
}

fn no_wifi_hardware_is_said_and_never_scanned() {
    let s = enter_asks_nothing(0, NO_HARDWARE);
    assert_eq!(row(&s, Live::WifiLink), NO_HARDWARE);
    assert_eq!(NO_HARDWARE, "No Wi-Fi hardware found");
    enter_asks_nothing(1, NO_DRIVER);
}

fn bt_read(s: &State, which: BtLive) -> String {
    let mut b = ValBuf::new();
    bt(&mut b, s, which);
    String::from(b.as_str())
}

/// The Bluetooth page with the switch on and the driver at `reach`.
fn bluetooth(reach: Reach) -> State {
    let mut s = general(1);
    s.section = Section::Bluetooth;
    settings_screen_proofs::settings::state::store_value(
        &mut s,
        nonos_policy_proto::Field::BluetoothRadio,
        settings_screen_proofs::settings::state::FieldValue::Bool(true),
    );
    s.bt.reach = reach;
    if reach == Reach::Answered {
        s.bt.health = Some(Health { version: VERSION, controller: false });
    }
    s
}

fn no_bluetooth_hardware_is_said_and_asked_nothing() {
    for (reach, said) in [
        (Reach::Answered, "No Bluetooth hardware found"),
        (Reach::NoService, "Bluetooth is not running"),
    ] {
        let mut s = bluetooth(reach);
        assert_eq!(bt_read(&s, BtLive::Controller), said);
        let badge = if reach == Reach::Answered { NONE_HERE } else { "Off" };
        assert_eq!(bt_pill(&s).0.as_str(), badge, "the badge, not a dash");
        for key in [BtKey::Scan, BtKey::Pair] {
            s.bt.notice = None;
            let step = act(&mut s.bt, key);
            assert!(matches!(step, Step::Shown), "{key:?} asks the driver nothing");
            assert_eq!(s.bt.notice, Some(said), "{key:?} says why");
        }
    }
}

/// Held in the Power test: the text size is one setting for the process.
pub fn no_radio_hardware_reads_plainly_and_asks_nothing() {
    no_wifi_hardware_is_said_and_never_scanned();
    no_bluetooth_hardware_is_said_and_asked_nothing();
    check("settings_wifi_no_hardware_usual", &shot(&enter_asks_nothing(0, NO_HARDWARE)));
    check("settings_bt_no_hardware_usual", &shot(&bluetooth(Reach::Answered)));
}

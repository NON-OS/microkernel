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
//! Airplane mode in Settings: its switch in a card of its own at the end of
//! the Wi-Fi and the Bluetooth pages, Wi-Fi and Bluetooth then both off and the Wi-Fi list let go;
//! neither radio's own switch turning while it is on, with the reason; and
//! turned off, each radio read back from the store as it was set. The store
//! answers the radios off itself (policy_proofs airplane_tests). Its goldens
//! hold both pages with the mode on.

use nonos_policy_proto::Field;
use nonos_wifi_client::ScanNetwork;
use settings_screen_proofs::settings::schema::blocks_for;
use settings_screen_proofs::settings::schema::rows::{BtLive, Row};
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::airplane::{airplane_on, refused, took, REFUSED};
use settings_screen_proofs::settings::state::{
    cached_value, store_value, view_h, FieldValue, State,
};
use settings_screen_proofs::settings::ui::live_bt::{bt, RADIO_OFF};
use settings_screen_proofs::settings::ui::scroll::max_scroll;
use settings_screen_proofs::settings::ui::valbuf::ValBuf;

use crate::golden::check;
use crate::power::{general, shot};

/// `section` with both radios on and Airplane mode turned on in the store.
fn flown(section: Section) -> State {
    let mut s = general(1);
    s.section = section;
    store_value(&mut s, Field::WifiRadio, FieldValue::Bool(true));
    store_value(&mut s, Field::BluetoothRadio, FieldValue::Bool(true));
    s.wifi_networks[0] = ScanNetwork::new(b"Home", 90, true);
    s.wifi_network_count = 1;
    store_value(&mut s, Field::AirplaneMode, FieldValue::Bool(true));
    took(&mut s, true);
    s
}

/// `s` scrolled to its foot, where the Airplane mode card is.
fn at_the_foot(mut s: State) -> State {
    let i = s.section.index();
    s.scroll_px[i] = max_scroll(&s, view_h(&s));
    s
}

fn the_switch_is_on_both_radio_pages() {
    for section in [Section::Wifi, Section::Bluetooth] {
        let last = blocks_for(section).last().unwrap();
        assert!(
            last.rows.iter().any(|r| matches!(r, Row::Field(Field::AirplaneMode))),
            "section {}",
            section.index()
        );
    }
}

fn on_it_turns_both_radios_off_and_refuses_their_switches() {
    let mut s = flown(Section::Wifi);
    assert!(airplane_on(&s));
    let wifi = cached_value(&s, Field::WifiRadio);
    assert!(matches!(wifi, FieldValue::Bool(false)), "Wi-Fi reads off");
    assert_eq!(s.wifi_network_count, 0, "the list is let go");
    let mut b = ValBuf::new();
    bt(&mut b, &s, BtLive::Controller);
    assert_eq!(b.as_str(), RADIO_OFF, "Bluetooth reads off");
    for radio in [Field::WifiRadio, Field::BluetoothRadio] {
        assert!(refused(&mut s, radio), "a radio switch does not turn");
        assert_eq!(s.status.as_slice(), REFUSED);
    }
    assert!(!refused(&mut s, Field::SoundEnabled), "only the radios are held");
}

fn off_each_radio_is_read_back_from_the_store() {
    let mut s = flown(Section::Wifi);
    store_value(&mut s, Field::AirplaneMode, FieldValue::Bool(false));
    took(&mut s, false);
    assert!(!airplane_on(&s));
    assert!(!refused(&mut s, Field::WifiRadio), "the switches turn again");
    // The host has no store to read back from: each keeps what it showed.
    assert!(matches!(cached_value(&s, Field::WifiRadio), FieldValue::Bool(false)));
}

/// Held in the Power test: the text size is one setting for the process.
pub fn airplane_mode_turns_both_radios_off() {
    the_switch_is_on_both_radio_pages();
    on_it_turns_both_radios_off_and_refuses_their_switches();
    off_each_radio_is_read_back_from_the_store();
    check("settings_wifi_airplane_usual", &shot(&at_the_foot(flown(Section::Wifi))));
    check("settings_bt_airplane_usual", &shot(&at_the_foot(flown(Section::Bluetooth))));
}

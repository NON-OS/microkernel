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
//! The Wi-Fi networks list in plain words: each network's signal as Strong,
//! Good or Weak, then whether it needs a password, is saved, or is open,
//! which says "Not protected: others nearby can see what you send". The
//! saved networks head the list, then the strongest. Its golden holds the
//! list in that order at the usual text.

use nonos_app_skeleton::KEY_DOWN;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::widgets::text;
use nonos_wifi_client::ScanNetwork;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::wifi::order::order;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::net_lines::{self, guard, NEEDS_PASSWORD, OPEN, SAVED};
use settings_screen_proofs::settings::ui::net_signal::{GOOD, STRONG, WEAK};
use settings_screen_proofs::settings::ui::valbuf::{ValBuf, CAP};

use crate::golden::check;
use crate::power::{general, key, shot};

/// A scan heard in no order, with "Attic" (weak, open) and "Home" saved.
const HEARD: [(&[u8], u8, bool); 6] = [
    (b"Neighbour 5G", 95, true),
    (b"Attic", 12, false),
    (b"Station Cafe", 45, false),
    (b"Home", 40, true),
    (b"Bakery", 45, true),
    (b"Office", 80, true),
];

fn heard() -> State {
    let mut s = general(1);
    s.section = Section::Wifi;
    for (i, &(ssid, signal, secured)) in HEARD.iter().enumerate() {
        s.wifi_networks[i] = ScanNetwork::new(ssid, signal, secured);
    }
    s.wifi_network_count = HEARD.len();
    s.wifi.saved[0] = ScanNetwork::new(b"Home", 0, true);
    s.wifi.saved[1] = ScanNetwork::new(b"Attic", 0, false);
    s.wifi.saved_count = 2;
    s
}

fn names(s: &State) -> Vec<String> {
    (0..s.wifi_network_count).map(|i| net_lines::name(s, i).to_string()).collect()
}

fn note(s: &State, i: usize) -> String {
    let mut b = ValBuf::new();
    net_lines::note(s, i, &mut b);
    b.as_str().to_string()
}

/// Saved first, strongest first within each, names breaking a tie; the
/// cursor follows the network it was on.
fn saved_then_strongest() {
    let mut s = heard();
    s.wifi_cursor = 4;
    order(&mut s);
    let want = ["Home", "Attic", "Neighbour 5G", "Office", "Bakery", "Station Cafe"];
    assert_eq!(names(&s), want);
    assert_eq!(net_lines::name(&s, s.wifi_cursor), "Bakery", "the cursor kept its network");
    order(&mut s);
    assert_eq!(names(&s), want, "the same scan reads the same");
}

/// Each network's note, in the order the list now reads.
fn each_note_in_words() {
    let mut s = heard();
    order(&mut s);
    let want = [
        "Good signal. Saved",
        "Weak signal. Saved. Not protected: others nearby can see what you send",
        "Strong signal. Needs a passphrase",
        "Strong signal. Needs a passphrase",
        "Good signal. Needs a passphrase",
        "Good signal. Not protected: others nearby can see what you send",
    ];
    for (i, w) in want.iter().enumerate() {
        assert_eq!(note(&s, i), *w, "row {i}");
    }
    let spoken = net_lines::spoken(&s, 5);
    assert_eq!(
        spoken,
        "Station Cafe. Good signal. Not protected: others nearby can see what you send"
    );
}

/// Every note whole: none longer than the buffer it is built in, so none
/// is cut, the longest among them included.
fn every_note_fits_whole() {
    for signal in [STRONG, GOOD, WEAK] {
        for (saved, secured) in [(true, true), (true, false), (false, true), (false, false)] {
            let (a, b) = guard(saved, secured);
            let parts: Vec<&str> = [Some(signal), a, b].into_iter().flatten().collect();
            let line = parts.join(". ");
            assert!(line.len() <= CAP, "{line:?} is {} of {CAP}", line.len());
        }
    }
    assert_eq!(guard(false, false).1, Some(OPEN));
    assert_eq!(guard(false, true).1, Some(NEEDS_PASSWORD));
    assert_eq!(guard(true, true), (Some(SAVED), None));
    let w = text::width(OPEN, scale().font(TextRole::Body.px()));
    assert!(w > 0, "the warning is drawn");
}

/// Held in the Power test: the text size is one setting for the process.
pub fn the_networks_list_reads_in_plain_words() {
    saved_then_strongest();
    each_note_in_words();
    every_note_fits_whole();
    let mut s = heard();
    order(&mut s);
    // Down twice: the pane then shows the list from its head.
    for _ in 0..2 {
        key(&mut s, KEY_DOWN);
    }
    check("settings_wifi_list_ordered_usual", &shot(&s));
}

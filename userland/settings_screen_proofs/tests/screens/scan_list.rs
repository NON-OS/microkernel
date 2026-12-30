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

//! The Wi-Fi scan list by keyboard alone, at every text size: a long name
//! wraps in its row rather than being cut, a name with no spaces breaks
//! inside it, a network with no name says so, and each row's signal is
//! said in words, so what is shown is also what is spoken. Its goldens
//! hold the list at the usual and the largest text, and the top of the
//! page, with the Connection card's note on which networks join.

use nonos_app_skeleton::KEY_DOWN;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::{text, Rect};
use nonos_wifi_client::{ConnectResult, ScanNetwork, ScanStats};
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::wifi::kinds::WifiConnect;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::metrics::metrics;
use settings_screen_proofs::settings::ui::net_empty::empty_scan;
use settings_screen_proofs::settings::ui::net_lines::{self, NO_NAME};
use settings_screen_proofs::settings::ui::net_signal::signal_words;
use settings_screen_proofs::settings::ui::valbuf::ValBuf;
use settings_screen_proofs::settings::ui::walk::{walk, Item};

use crate::golden::check;
use crate::power::{general, key, shot};

/// 32 bytes, the longest a name can be, and no space to break at.
const UNBROKEN: &[u8] = b"WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW";

const NETWORKS: [(&[u8], u8, bool); 5] = [
    (b"Home", 90, true),
    (b"Riverside Library Public Wi-Fi", 45, true),
    (UNBROKEN, 40, true),
    (b"Station Cafe", 10, false),
    (b"", 70, true),
];

/// The Wi-Fi page at text step `step`, with a scan's results, "Home" saved.
fn scanned(step: u8) -> State {
    let mut s = general(step);
    s.section = Section::Wifi;
    for (i, &(ssid, signal, secured)) in NETWORKS.iter().enumerate() {
        s.wifi_networks[i] = ScanNetwork::new(ssid, signal, secured);
    }
    s.wifi_network_count = NETWORKS.len();
    s.wifi.saved[0] = s.wifi_networks[0];
    s.wifi.saved_count = 1;
    s
}

fn spoken(s: &State, i: usize) -> String {
    net_lines::spoken(s, i)
}

/// What is spoken for each row as Down walks the list.
fn said_in_words() {
    let mut s = scanned(1);
    let want = [
        "Home. Strong signal. Saved",
        "Riverside Library Public Wi-Fi. Good signal. Needs a passphrase",
        "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW. Good signal. Needs a passphrase",
        "Station Cafe. Weak signal. Not protected: others nearby can see what you send",
        "Network with no name shown. Strong signal. Needs a passphrase",
    ];
    for (i, w) in want.iter().enumerate() {
        assert_eq!(s.wifi_cursor, i);
        assert_eq!(spoken(&s, i), *w);
        key(&mut s, KEY_DOWN);
    }
    assert_eq!(net_lines::name(&s, 4), NO_NAME);
    let words: Vec<_> = [0, 1, 25, 26, 50, 51, 75, 76, 100, 255].map(signal_words).into();
    assert_eq!(
        words,
        [
            "Weak signal",
            "Weak signal",
            "Weak signal",
            "Good signal",
            "Good signal",
            "Strong signal",
            "Strong signal",
            "Strong signal",
            "Strong signal",
            "Strong signal",
        ]
    );
}

/// Every row's lines, at every text size, are within its label column and
/// within its height, and no name is cut short.
fn wrapped_rows_fit_at_every_text_size() {
    for step in 0..text_scale::step_count() {
        let s = scanned(step);
        let m = metrics();
        let card_w = s.win_w.saturating_sub(m.sidebar_w + m.pane_pad_x * 2);
        let px = net_lines::body_px();
        walk(&s, |y, h, item| {
            let Item::Network(i) = item else { return };
            let at = Rect { x: m.pane_pad_x, y, w: card_w, h };
            let col = net_lines::column(&s, i, at);
            let mut note = ValBuf::new();
            net_lines::note(&s, i, &mut note);
            let name = net_lines::name(&s, i);
            let (names, notes) = net_lines::lines(&name, note.as_str(), col.w);
            let rejoined: String = names.iter().map(|&(a, b)| &name[a..b]).collect();
            assert_eq!(rejoined.replace(' ', ""), name.replace(' ', ""), "step {step}");
            for (a, b) in names.iter().copied() {
                let w = text::width(&name[a..b], px);
                assert!(w <= col.w, "step {step}: {:?} is {w} px of {}", &name[a..b], col.w);
            }
            for (a, b) in notes.iter().copied() {
                assert!(text::width(&note.as_str()[a..b], px) <= col.w, "step {step}");
            }
            let n = (names.len().max(1) + notes.len().max(1)) as u32;
            assert!(net_lines::block(n) <= h, "step {step}: row {i} needs more than {h}");
            assert_eq!(n, net_lines::count(&s, i, s.win_w), "step {step}: row {i}");
        });
    }
    let big = scanned(text_scale::step_count() - 1);
    assert!(net_lines::count(&big, 2, big.win_w) > 2, "the unbroken name wraps");
}

/// Held in the Power test: the text size is one setting for the process.
pub fn the_scan_list_wraps_and_matches_its_goldens() {
    said_in_words();
    wrapped_rows_fit_at_every_text_size();
    let mut big = scanned(text_scale::step_count() - 1);
    key(&mut big, KEY_DOWN);
    key(&mut big, KEY_DOWN);
    check("settings_wifi_scan_largest", &shot(&big));
    let mut usual = scanned(1);
    for _ in 1..NETWORKS.len() {
        key(&mut usual, KEY_DOWN);
    }
    check("settings_wifi_scan_usual", &shot(&usual));
    check("settings_wifi_top_usual", &shot(&scanned(1)));
    let mut failed = scanned(1);
    let wrong = ConnectResult { code: -6, sent: 4, eapol: 2, ..Default::default() };
    failed.wifi_connect = WifiConnect::Failed(wrong);
    check("settings_wifi_join_failed_usual", &shot(&failed));
    let mut gone = scanned(1);
    gone.wifi_connect = WifiConnect::Connected;
    gone.wifi.link =
        crate::wifi_join::joined_then(false, nonos_wifi_client::LinkEnded::Lost).wifi.link;
    check("settings_wifi_network_lost_usual", &shot(&gone));
    let mut weak = scanned(1);
    weak.wifi.join_net = weak.wifi_networks[3];
    weak.wifi_connect = WifiConnect::Failed(ConnectResult { code: -2, ..Default::default() });
    check("settings_wifi_join_weak_usual", &shot(&weak));
    let mut none = scanned(1);
    none.wifi_network_count = 0;
    none.wifi_diag.stats = ScanStats { steps: 38, raw: 0, beacons: 0 };
    for _ in 0..8 {
        key(&mut none, KEY_DOWN);
    }
    check("settings_wifi_none_heard_usual", &shot(&none));
    empty_in_words();
    text_scale::set_steps(1);
}

/// An empty list says in words why, from what the driver counted; the
/// counts stay, the one sign on a boot without serial of where receiving
/// stops, and the longest line is no longer than the counts alone were.
fn empty_in_words() {
    let said = |steps, raw, beacons| {
        let mut b = ValBuf::new();
        empty_scan(&mut b, ScanStats { steps, raw, beacons });
        b.as_str().to_string()
    };
    assert_eq!(said(0, 0, 0), "No networks found");
    assert_eq!(said(38, 0, 0), "No networks: nothing heard on any channel");
    assert_eq!(said(38, 120, 0), "No networks: 120 frames, none from a network");
    assert_eq!(said(38, 120, 7), "No networks: 7 beacons, none could be listed");
    let was = "No networks: 4294967295 frames, 4294967295 beacons heard".len();
    for (raw, beacons) in [(0, 0), (u32::MAX, 0), (u32::MAX, u32::MAX)] {
        assert!(said(u32::MAX, raw, beacons).len() < was, "{raw} {beacons}");
    }
}

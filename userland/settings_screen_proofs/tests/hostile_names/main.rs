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

//! The Wi-Fi page listing networks whose access points name themselves to
//! deceive or to break the page: a newline and an escape sequence, a
//! direction override, a mark of no width, octets that are not UTF-8, a
//! name of NULs, one of spaces. Each row's name, what a screen reader says
//! of it, and the "Joining" line hold no character that would move, hide
//! or turn what is drawn; a name of nothing but spaces reads as a network
//! with no name shown; a name of another script is shown as it is; and the
//! page paints with them all listed.

use nonos_app_skeleton::PaintBuffer;
use nonos_wifi_client::ScanNetwork;
use settings_screen_proofs::settings::paint::paint;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::wifi::pending::{Pending, Work};
use settings_screen_proofs::settings::state::{state_new, State};
use settings_screen_proofs::settings::ui::live_wifi::join;
use settings_screen_proofs::settings::ui::net_lines::{name, spoken, NO_NAME};
use settings_screen_proofs::settings::ui::valbuf::ValBuf;

const HOSTILE: [&[u8]; 8] = [
    b"Free\nWiFi\x1b[2J",
    "Bank\u{202E}gnikool".as_bytes(),
    "ho\u{200B}me".as_bytes(),
    &[0xff, 0xfe, b'x', 0xc3],
    b"\0\0\0\0",
    b"    ",
    "Caf\u{E9} \u{65E5}\u{672C}".as_bytes(),
    &[b'z'; 32],
];

fn unshown(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}')
        || c == '\u{FEFF}'
}

fn clean(what: &str, text: &str) {
    assert!(!text.chars().any(unshown), "{what}: {text:?}");
}

fn page() -> State {
    let mut s = state_new();
    (s.win_w, s.win_h) = (928, 593);
    s.section = Section::Wifi;
    for (i, n) in HOSTILE.iter().enumerate() {
        s.wifi_networks[i] = ScanNetwork::new(n, 30 + i as u8 * 8, i % 2 == 0);
    }
    s.wifi_network_count = HOSTILE.len();
    s
}

#[test]
fn hostile_network_names_are_shown_safely_everywhere_on_the_page() {
    let mut s = page();
    for i in 0..HOSTILE.len() {
        let shown = name(&s, i);
        clean("the row's name", shown.as_str());
        clean("what is spoken", &spoken(&s, i));
        s.wifi.join_net = s.wifi_networks[i];
        s.wifi.pending = Pending::ask(Work::Join, 0);
        let mut b = ValBuf::new();
        join(&mut b, &s);
        assert!(b.as_str().starts_with("Joining "), "{:?}", b.as_str());
        clean("the joining line", b.as_str());
    }
    s.wifi.pending = Pending::Idle;
    assert_eq!(name(&s, 0).as_str(), "Free?WiFi?[2J");
    assert_eq!(name(&s, 1).as_str(), "Bank?gnikool");
    assert_eq!(name(&s, 4).as_str(), "????", "NULs shown, not hidden");
    assert_eq!(name(&s, 5).as_str(), NO_NAME, "spaces alone: no name shown");
    assert_eq!(name(&s, 6).as_str(), "Caf\u{E9} \u{65E5}\u{672C}", "other scripts kept");
    assert_eq!(name(&s, 7).as_str().len(), 32);
    let mut px = vec![0u32; (s.win_w * s.win_h) as usize];
    let (w, h) = (s.win_w, s.win_h);
    paint(&s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    drop(nonos_toolkit::text::watch::take());
    assert!(px.iter().any(|&p| p != 0), "the page painted");
}

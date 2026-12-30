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

//! A network that gives an address but leads nowhere, or puts a sign-in page
//! in front of every site, reads "Connected, but no internet" on the Network
//! page. Settings only asks net.core what the lookups apps asked came to;
//! nothing goes out to find out, and nothing is opened for the person. Its
//! golden holds the page as it reads then.

use nonos_app_skeleton::{KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_PAGE_DOWN};
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::text;
use settings_screen_proofs::settings::schema::rows::Tone;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::live_net::{
    link_note, link_state, NO_CARD_WHY, NO_INTERNET, NO_LEASE, SIGN_IN, SIGN_IN_WHY,
};
use settings_screen_proofs::settings::ui::sign_in_page::{dialog, BODY, TITLE};
use settings_screen_proofs::wifi::reach_read::{says_no_internet, says_sign_in};
use settings_screen_proofs::wifi::{Lease, NetStatus};

use crate::golden::check;

const CAFE: Lease = Lease { ip: [10, 3, 0, 7], prefix: 24, gw: [10, 3, 0, 1], dns: [10, 3, 0, 1] };

fn bound(no_internet: bool) -> State {
    let mut s = crate::power::general(1);
    s.section = Section::Network;
    s.wifi_diag.net = NetStatus::Bound { lease: CAFE, port: 1 };
    s.wifi_diag.no_internet = no_internet;
    s
}

fn said(s: &State) -> (String, Tone) {
    let (b, tone) = link_state(s);
    (b.as_str().to_string(), tone)
}

#[test]
fn net_cores_byte_for_no_internet_is_read_and_nothing_else_is() {
    assert!(says_no_internet(&[2]));
    for body in [&[0u8][..], &[1], &[3], &[]] {
        assert!(!says_no_internet(body), "{body:?}");
    }
}

/*
 * A network with no way out, or a sign-in page, read "Connected", as if the
 * internet were there. It now says it is not.
 */
#[test]
fn a_network_that_leads_nowhere_says_so_and_one_that_does_says_connected() {
    assert_eq!(NO_INTERNET, "Connected, but no internet");
    assert!(said(&bound(true)) == (NO_INTERNET.to_string(), Tone::Warn));
    assert!(said(&bound(false)) == ("Connected".to_string(), Tone::Ok));
    let mut waiting = bound(true);
    waiting.wifi_diag.net = NetStatus::Unbound { port: 1 };
    assert_ne!(said(&waiting).0, NO_INTERNET);
}

#[test]
fn the_words_are_plain() {
    for words in [NO_INTERNET, SIGN_IN, SIGN_IN_WHY, TITLE, BODY] {
        let low = words.to_lowercase();
        for jargon in ["dns", "dhcp", "gateway", "portal", "captive", "probe", "lease"] {
            assert!(!low.contains(jargon), "{words}: {jargon}");
        }
        assert!(!words.chars().any(|c| c.is_ascii_digit()), "{words}");
    }
}

#[test]
fn net_cores_byte_for_a_sign_in_is_read_and_nothing_else_is() {
    assert!(says_sign_in(&[1]));
    for body in [&[0u8][..], &[2], &[]] {
        assert!(!says_sign_in(body), "{body:?}");
    }
}

/*
 * A network that answers every site itself read only "no internet", which
 * did not say what the person could do. It now says it wants a sign-in, and
 * under it that NØNOS opens nothing for it.
 */
#[test]
fn a_network_wanting_a_sign_in_says_so_and_opens_nothing() {
    let mut s = bound(true);
    s.wifi_diag.sign_in = true;
    assert!(said(&s) == (SIGN_IN.to_string(), Tone::Warn));
    assert_eq!(link_note(&s), Some(SIGN_IN_WHY));
    assert!(SIGN_IN_WHY.contains("which NØNOS does not open"));
    assert_eq!(link_note(&bound(true)), None);
    let mut out = bound(false);
    out.wifi_diag.sign_in = true;
    assert!(said(&out) == ("Connected".to_string(), Tone::Ok));
    assert_eq!(link_note(&out), None);
    let mut waiting = s;
    waiting.wifi_diag.net = NetStatus::Unbound { port: 1 };
    assert_eq!(link_note(&waiting), None);
}

fn source(rel: &str) -> String {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_settings/src").join(rel);
    std::fs::read_to_string(&path).expect(rel)
}

// Settings asks net.core, on this computer, and opens nothing: no page is
// pushed in front of the person.
#[test]
fn settings_asks_only_net_core_and_opens_nothing() {
    let read = source("wifi/reach_read.rs");
    assert!(read.contains("const NET_DHCP_SERVICE: &[u8] = b\"net.dhcp.client\";"));
    assert_eq!(read.matches("ipc_call(").count(), 1);
    let status = source("settings/state/wifi/status.rs");
    for (name, src) in [("reach_read", &read), ("status", &status)] {
        for word in ["spawn", "browser", "launch", "connect(", "udp", "tcp"] {
            assert!(!src.contains(word), "{name} has {word}");
        }
    }
    // Asked only once a lease is bound, whatever rustfmt makes of the line.
    let flat: String = status.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains(
        "no_internet = matches!(state.wifi_diag.net, NetStatus::Bound { .. }) && crate::wifi::reach_read::no_internet();"
    ));
    assert!(flat.contains(
        "sign_in = state.wifi_diag.no_internet && crate::wifi::reach_read::wants_sign_in();"
    ));
}

/// The line is no wider than the longest one this row already shows, at
/// every text size, and fits the 72 bytes the row holds. Called from the
/// one test that changes the text size.
pub fn the_value_fits_at_every_text_size() {
    for words in [NO_INTERNET, SIGN_IN] {
        assert!(words.len() <= 72);
        for step in 0..text_scale::step_count() {
            let _ = crate::power::general(step);
            let px = scale().font(TextRole::Body.px());
            let (ours, longest) = (text::width(words, px), text::width(NO_LEASE, px));
            assert!(ours <= longest, "{words} at step {step}: {ours} px, the row holds {longest}");
        }
    }
}

/// The golden, checked from the one test that changes the text size.
/// The page is read to its end, where the Connection row is: End, then Page
/// Down for the rows under the last control.
pub fn matches_its_golden() {
    let mut s = bound(true);
    crate::power::key(&mut s, KEY_END);
    crate::power::key(&mut s, KEY_PAGE_DOWN);
    check("settings_network_no_internet", &crate::power::shot(&s));
}

fn wants_sign_in() -> State {
    let mut s = bound(true);
    s.wifi_diag.sign_in = true;
    s
}

/*
 * What such a network asks, and why its page is not opened, was nowhere to
 * be read. S on the Network page now opens a page that says so, only when
 * asked, and it closes on Escape, Enter, Space or a press.
 */
#[test]
fn s_opens_the_sign_in_page_only_when_asked_and_it_closes() {
    let mut s = wants_sign_in();
    let before = crate::power::shot(&s).px;
    crate::power::key(&mut s, b's' as u32);
    assert!(s.wifi_diag.sign_in_open);
    assert!(crate::power::shot(&s).px != before, "the page is drawn");
    let cursor = s.cursor[s.section.index()];
    crate::power::key(&mut s, KEY_DOWN);
    assert_eq!(s.cursor[s.section.index()], cursor, "no key reaches the page under it");
    assert!(s.wifi_diag.sign_in_open);
    for close in [KEY_ESC, KEY_ENTER, 0x20] {
        crate::power::key(&mut s, b'S' as u32);
        assert!(s.wifi_diag.sign_in_open);
        crate::power::key(&mut s, close);
        assert!(!s.wifi_diag.sign_in_open, "{close:#x} closes it");
    }
}

#[test]
fn s_opens_nothing_where_there_is_nothing_to_explain() {
    let mut no_sign_in = bound(true);
    crate::power::key(&mut no_sign_in, b's' as u32);
    assert!(!no_sign_in.wifi_diag.sign_in_open);
    let mut elsewhere = wants_sign_in();
    elsewhere.section = Section::General;
    crate::power::key(&mut elsewhere, b's' as u32);
    assert!(!elsewhere.wifi_diag.sign_in_open);
}

/// What the passphrase field holds, as text.
fn passphrase(s: &State) -> String {
    String::from_utf8_lossy(&s.wifi_pass.text.bytes[..s.wifi_pass.text.len]).into_owned()
}

/*
 * While a text field has the keyboard, letters go to the field and never
 * to a shortcut: an S typed into a Wi-Fi passphrase is part of it, on the
 * Wi-Fi page or with the Network page in view, and the sign-in page stays
 * shut.
 */
#[test]
fn s_typed_into_a_passphrase_is_the_passphrase_and_opens_nothing() {
    for section in [Section::Wifi, Section::Network] {
        let mut s = wants_sign_in();
        s.section = section;
        s.wifi_pass.active = true;
        for c in "sesame S open s".bytes() {
            crate::power::key(&mut s, c as u32);
        }
        assert!(!s.wifi_diag.sign_in_open, "page {}: the page stayed shut", section.index());
        if section == Section::Wifi {
            assert_eq!(passphrase(&s), "sesame S open s", "the passphrase is whole");
        }
        assert!(s.wifi_pass.active, "page {}: the field still has the keyboard", section.index());
    }
}

/// The page is read whole at every text size: nothing of it is cut.
/// Called from the one test that changes the text size.
pub fn the_sign_in_page_is_read_whole_at_every_text_size() {
    use nonos_toolkit::widgets::Rect;
    for step in 0..text_scale::step_count() {
        let s = crate::power::general(step);
        let at = Rect { x: 0, y: 0, w: s.win_w, h: s.win_h };
        assert!(!dialog().cut(at), "text step {step}");
    }
}

// The page and its keys open nothing and send nothing: no program is
// started, no connection made, nothing asked of another service.
#[test]
fn the_sign_in_page_opens_nothing_and_sends_nothing() {
    for rel in ["settings/ui/sign_in_page.rs", "settings/event/sign_in_key.rs"] {
        let code: String = source(rel)
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        for word in
            ["spawn", "launch", "browser", "connect", "ipc_call", "service_lookup", "udp", "tcp"]
        {
            assert!(!code.contains(word), "{rel} has {word}");
        }
    }
    let status = source("settings/state/wifi/status.rs");
    assert!(status.contains("state.wifi_diag.sign_in_open &= state.wifi_diag.sign_in;"));
    let section = source("settings/state/set_section.rs");
    assert!(section.contains("state.wifi_diag.sign_in_open &= section == Section::Network;"));
}

/*
 * With no card NØNOS can start, the Connection row said so and nothing
 * more. The line under it now says what can stand in for a card.
 */
#[test]
fn no_card_says_what_can_stand_in_for_one() {
    let mut s = bound(false);
    s.wifi_diag.net = NetStatus::NoCard;
    assert_eq!(link_note(&s), Some(NO_CARD_WHY));
    assert!(NO_CARD_WHY.contains("USB Ethernet adapter") && NO_CARD_WHY.contains("phone"));
}

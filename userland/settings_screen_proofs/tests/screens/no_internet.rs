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

use nonos_app_skeleton::{KEY_END, KEY_PAGE_DOWN};
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::text;
use settings_screen_proofs::settings::schema::rows::Tone;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::live_net::{
    link_note, link_state, NO_INTERNET, NO_LEASE, SIGN_IN, SIGN_IN_WHY,
};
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
    for words in [NO_INTERNET, SIGN_IN, SIGN_IN_WHY] {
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
    assert!(SIGN_IN_WHY.contains("opens no page by itself"));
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

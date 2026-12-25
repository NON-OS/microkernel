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

//! A saved network that goes away and comes back. While it is gone the link
//! row says it joins again once it is back, as net_core's rejoin does for a
//! saved network on a boot that keeps state; once the link is up again with
//! no join from the page, the row says "Rejoined". A network not saved is
//! not joined again, so its page still says to join it; one the person left
//! is not lost at all.

use nonos_wifi_client::{parse_link, Link, LinkEnded, ScanNetwork};
use settings_screen_proofs::settings::schema::rows::Tone;
use settings_screen_proofs::settings::state::wifi::kinds::WifiConnect;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::live_link::{rejoin, REJOINED, REJOINS};
use settings_screen_proofs::settings::ui::live_wifi::{join_note, NET_GONE_BACK, NET_GONE_NOTE};
use settings_screen_proofs::settings::ui::valbuf::ValBuf;

use crate::wifi_join::joined_then;

const HOME: &[u8] = b"Home";

/// The link up on `ssid`, as a driver's link reply carries it.
fn up_on(ssid: &[u8]) -> Link {
    let mut body = vec![1, 0, 0, 0, 0, 0, 0, ssid.len() as u8];
    body.extend_from_slice(ssid);
    body.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
    parse_link(&body).expect("a link reply")
}

/// The link down, ended as `ended`: a link that is down names no network.
fn down(ended: LinkEnded) -> Link {
    let mut l = Link::default();
    l.ended = ended;
    l
}

/// A page joined to Home, on a boot that keeps state, Home saved or not.
fn page(saved: bool) -> State {
    let mut s = joined_then(true, LinkEnded::No);
    s.wifi.keeps = true;
    if saved {
        s.wifi.saved[0] = ScanNetwork::new(HOME, 80, true);
        s.wifi.saved_count = 1;
    }
    see(&mut s, up_on(HOME));
    s
}

/// The page refreshes and reads `l`.
fn see(s: &mut State, l: Link) {
    s.wifi.link = Some(l);
    s.wifi.note_link();
}

/// What the link row says once a driver has answered: the rejoin's line,
/// else the plain one for a link up.
fn link_row(s: &State) -> (String, Tone) {
    let mut b = ValBuf::new();
    match rejoin(&mut b, s) {
        Some(tone) => (b.as_str().to_string(), tone),
        None if s.wifi.joined().is_some() => ("Connected to Home".to_string(), Tone::Ok),
        None => ("Not connected".to_string(), Tone::Idle),
    }
}

#[test]
fn a_saved_network_lost_and_back_says_rejoined() {
    let mut s = page(true);
    assert_eq!(link_row(&s).0, "Connected to Home");
    see(&mut s, down(LinkEnded::Lost));
    assert_eq!(link_row(&s), (format!("Lost Home{REJOINS}"), Tone::Warn));
    assert_eq!(join_note(&s), Some(NET_GONE_BACK), "it is not left to the person");
    // Unheard for a while: each refresh still says it rejoins.
    see(&mut s, down(LinkEnded::Lost));
    assert_eq!(link_row(&s).0, format!("Lost Home{REJOINS}"));
    see(&mut s, up_on(HOME));
    assert_eq!(link_row(&s), (format!("{REJOINED}Home"), Tone::Ok));
    assert_eq!(join_note(&s), None);
    // It stays said on later refreshes.
    see(&mut s, up_on(HOME));
    assert_eq!(link_row(&s).0, "Rejoined Home");
}

#[test]
fn a_join_from_the_page_ends_the_rejoined_line() {
    let mut s = page(true);
    see(&mut s, down(LinkEnded::Lost));
    see(&mut s, up_on(HOME));
    s.wifi.forget_rejoin();
    assert_eq!(link_row(&s).0, "Connected to Home");
}

#[test]
fn a_network_not_saved_still_says_to_join_it_again() {
    let mut s = page(false);
    see(&mut s, down(LinkEnded::Lost));
    assert!(!s.wifi.rejoins());
    assert!(!link_row(&s).0.contains(REJOINS));
    assert_eq!(join_note(&s), Some(NET_GONE_NOTE));
}

#[test]
fn a_boot_that_keeps_nothing_rejoins_nothing() {
    let mut s = page(true);
    s.wifi.keeps = false;
    see(&mut s, down(LinkEnded::Lost));
    assert!(!s.wifi.rejoins());
    assert_eq!(join_note(&s), Some(NET_GONE_NOTE));
}

#[test]
fn a_network_the_person_left_is_not_lost_or_rejoined() {
    let mut s = page(true);
    see(&mut s, down(LinkEnded::Lost));
    see(&mut s, down(LinkEnded::Left));
    assert!(!s.wifi.rejoins() && !s.wifi.lost_seen);
    see(&mut s, up_on(HOME));
    assert_eq!(link_row(&s).0, "Connected to Home", "a later join is not a rejoin");
    assert!(matches!(s.wifi_connect, WifiConnect::Connected));
}

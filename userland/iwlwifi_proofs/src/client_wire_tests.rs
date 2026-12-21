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

//! The client's side of the join wire, read from bodies laid out by hand:
//! which links pin WPA3 and on which network, an SSID longer than the
//! client keeps, a history with no join in it, the join body's bounds and
//! flags, and a connect reply too short for its counters.

use crate::client_join_wire::{encode_join, parse_connect_reply, parse_link, JoinFlags};
use crate::client_join_wire::{JOIN_BODY_MAX, JOIN_PASS_MAX};

/// A link body: associated, six octets the client skips, the SSID with its
/// length, the AKM, a six-octet history that says the link stands and no
/// join, then the Transition Disable bitmap.
fn link(associated: bool, ssid: &[u8], akm: u8, td: u8) -> Vec<u8> {
    let head = [u8::from(associated), 0, 0, 0, 0, 0, 0, ssid.len() as u8];
    [&head[..], ssid, &[akm], &[0; 6], &[td]].concat()
}

#[test]
fn a_link_pins_wpa3_by_sae_or_transition_disable_and_only_its_own() {
    let pins = |a, akm, td| parse_link(&link(a, b"home", akm, td)).unwrap().pins_wpa3();
    assert!(pins(true, 8, 0) && pins(true, 24, 0) && pins(true, 2, 1), "SAE, SAE-EXT-KEY, TD");
    assert!(!pins(true, 2, 0) && !pins(false, 8, 1), "PSK alone, or no link at all");
    let l = parse_link(&link(true, b"home", 8, 0)).unwrap();
    assert!(l.pins_wpa3_on(b"home") && !l.pins_wpa3_on(b"cafe"));
    assert!(l.joined_with_sae(b"home") && !l.joined_with_sae(b"cafe"));
    assert_eq!(l.last_join, None, "a history with sequence 0 holds no join");
}

#[test]
fn an_ssid_past_32_octets_is_cut_and_nothing_after_it_is_read() {
    let l = parse_link(&link(true, &[b'a'; 40], 8, 1)).unwrap();
    assert_eq!((l.ssid(), l.akm, l.transition_disable), (&[b'a'; 32][..], 0, 0));
}

#[test]
fn a_join_body_caps_the_passphrase_and_carries_its_flags() {
    let mut out = [0u8; JOIN_BODY_MAX];
    let flags = JoinFlags { wpa3_only: true, hidden: true };
    let n = encode_join(b"home", &[b'p'; 70], flags, &mut out);
    assert_eq!((n, out[5] as usize, out[n - 1]), (3 + 4 + JOIN_PASS_MAX, JOIN_PASS_MAX, 0b11));
}

#[test]
fn a_connect_reply_short_of_its_state_carries_only_its_code() {
    let mut body = [0u8; 32];
    (body[0], body[4]) = (7, 5);
    let r = parse_connect_reply(&body).unwrap();
    assert_eq!((r.code, r.sent), (7, 0));
}

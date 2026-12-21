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

//! The connect request a client sends the shared station: an SSID of 1
//! to 32 octets, a passphrase, then an optional flags octet; every
//! length is checked against the body.

use nonos_wifi_core::softmac::join::{parse_connect, FLAG_HIDDEN, FLAG_WPA3_ONLY};

fn body(ssid: &[u8], pass: &[u8], flags: &[u8]) -> Vec<u8> {
    [&[ssid.len() as u8][..], ssid, &[pass.len() as u8], pass, flags].concat()
}

#[test]
fn a_connect_body_is_read_with_every_length_checked() {
    let b = body(b"home", b"passw0rd", &[]);
    let r = parse_connect(&b).unwrap();
    assert_eq!(
        (r.ssid, r.pass, r.wpa3_only, r.hidden),
        (&b"home"[..], &b"passw0rd"[..], false, false)
    );
    assert!(parse_connect(&b[..5]).is_none(), "no passphrase length");
    assert!(parse_connect(&b[..b.len() - 1]).is_none(), "the passphrase runs past the body");
    assert!(parse_connect(&body(b"", b"x", &[])).is_none(), "an empty SSID");
    assert!(parse_connect(&body(&[b'a'; 32], b"", &[])).is_some(), "32 octets");
    assert!(parse_connect(&body(&[b'a'; 33], b"", &[])).is_none(), "an SSID longer than 32");
    assert!(parse_connect(&[]).is_none());
}

#[test]
fn each_flag_is_its_own_bit() {
    let (wpa3, hidden) =
        (body(b"home", b"", &[FLAG_WPA3_ONLY]), body(b"home", b"", &[FLAG_HIDDEN]));
    let r = parse_connect(&wpa3).unwrap();
    assert!(r.wpa3_only && !r.hidden);
    let r = parse_connect(&hidden).unwrap();
    assert!(!r.wpa3_only && r.hidden);
}

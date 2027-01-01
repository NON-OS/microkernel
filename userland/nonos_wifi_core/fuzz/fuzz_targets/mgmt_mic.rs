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

//! Any bytes as the management frames a protected link checks: the integrity
//! code at the end of a frame to all, in both ciphers, the same for a beacon,
//! and the SA Query, leave and country readers. Nothing panics; a frame
//! signed here verifies and, with any one covered byte changed, does not; a
//! frame nobody signed never does.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_wifi_core::bip_gmac::{self, BipGmacKey};
use nonos_wifi_core::dot11::auth::parse_leave;
use nonos_wifi_core::pmf::{
    bip_protect, bip_protect_beacon, bip_verify, bip_verify_beacon, parse_sa_query,
};
use nonos_wifi_core::regdom::parse_country;

const KEY: [u8; 16] = [0x33; 16];
const KEY256: [u8; 32] = [0x44; 32];
const AP: [u8; 6] = [2, 0, 0, 0, 0, 1];

/// Change one byte the code covers: an address, or the body from `from` on.
/// The duration and the sequence number may change in flight.
fn spoil(f: &[u8], at: u16, by: u8, from: usize) -> Vec<u8> {
    let mut g = f.to_vec();
    let covered = 18 + g.len() - from;
    let i = usize::from(at) % covered;
    g[if i < 18 { 4 + i } else { from + i - 18 }] ^= by.max(1);
    g
}

fn cmac(f: &[u8], ipn: u64, at: u16, by: u8) {
    assert!(bip_verify(f, &KEY).is_none() && bip_verify_beacon(f, &KEY).is_none());
    if let Some(s) = bip_protect(f, 4, ipn, &KEY) {
        // Neither a Protected frame nor one with the Order bit is under BIP.
        let m = bip_verify(&s, &KEY);
        assert_eq!(m.map(|m| (m.key_id, m.ipn)), (f[1] & 0xc0 == 0).then_some((4, ipn)));
        assert!(bip_verify(&spoil(&s, at, by, 24), &KEY).is_none());
    }
    if let Some(s) = bip_protect_beacon(f, 6, ipn, &KEY) {
        assert_eq!(bip_verify_beacon(&s, &KEY).is_some(), f[1] & 0xc0 == 0);
        assert!(bip_verify_beacon(&spoil(&s, at, by, 32), &KEY).is_none());
    }
}

fn gmac(f: &[u8], ipn: u64, at: u16, by: u8) {
    let key = BipGmacKey::new(4, KEY256).unwrap();
    assert!(bip_gmac::verify(&key, f, 0).is_err());
    let mut s = f.to_vec();
    if bip_gmac::protect(&key, ipn, &mut s).is_ok() {
        assert_eq!(bip_gmac::verify(&key, &s, ipn - 1).ok(), Some(ipn));
        assert!(bip_gmac::verify(&key, &s, ipn).is_err(), "a replay taken");
        // The HT Control field the Order bit adds is no part of the body.
        let body = if f[1] & 0x80 != 0 { 28 } else { 24 };
        assert!(bip_gmac::verify(&key, &spoil(&s, at, by, body), 0).is_err());
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&[n0, n1, a0, a1, by], f)) = data.split_first_chunk::<5>() else { return };
    let (ipn, at) = (u64::from(u16::from_le_bytes([n0, n1])), u16::from_le_bytes([a0, a1]));
    cmac(f, ipn, at, by);
    gmac(f, ipn, at, by);
    if let Some((action, txid)) = parse_sa_query(f) {
        assert_eq!((f[0], f[1], &f[2..4]), (8, action as u8, &txid[..]));
    }
    if let (Some(reason), Some(us)) = (parse_leave(f, &[0xff; 6], &AP), f.get(4..10)) {
        assert!(us == [0xff; 6] && f[10..16] == AP && matches!(f[0] & 0xfc, 0xa0 | 0xc0));
        assert_eq!(reason.to_le_bytes(), f[24..26]);
    }
    if let Some(c) = parse_country(f) {
        assert!(c.alpha2 == f[..2] && c.environment == f[2] && !c.channels.is_empty());
    }
});

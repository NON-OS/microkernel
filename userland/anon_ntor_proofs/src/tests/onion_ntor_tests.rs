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
//! Join.
//! hs-ntor and the cells it travels in, held to vectors/hs_ntor_vector.expect:
//! the formulas of Tor's src/test/hs_ntor_ref.py over fixed scalars,
//! cross-checked against that reference module itself when generated.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::hex;
use crate::onion::cells::{introduce1, introduce_ack, link_specifiers, rendezvous2};
use crate::onion::hs_ntor::{intro_keys, rend_keys};

const EXPECT: &str = include_str!("../../vectors/hs_ntor_vector.expect");

fn vector() -> BTreeMap<String, Vec<u8>> {
    EXPECT
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(k, v)| (String::from(k), hex(v.trim())))
        .collect()
}

fn k(v: &BTreeMap<String, Vec<u8>>, name: &str) -> [u8; 32] {
    v[name].clone().try_into().expect("32 bytes")
}

const AUTH: [u8; 32] = [0x41; 32];
const SUB: [u8; 32] = [0x42; 32];

#[test]
fn intro_keys_match_the_reference() {
    let v = vector();
    let keys = intro_keys(&k(&v, "dh_bx"), &AUTH, &k(&v, "X"), &k(&v, "B"), &SUB);
    assert_eq!(keys.enc.to_vec(), v["enc_key"]);
    assert_eq!(keys.mac.to_vec(), v["mac_key"]);
}

#[test]
fn rendezvous_keys_match_the_reference_and_expand_to_the_hop_keys() {
    let v = vector();
    let hop = rend_keys(
        &k(&v, "dh_yx"),
        &k(&v, "dh_bx"),
        &AUTH,
        &k(&v, "B"),
        &k(&v, "X"),
        &k(&v, "Y"),
        &k(&v, "auth_mac"),
    )
    .expect("the service's MAC matches");
    assert_eq!(hop.to_vec(), v["expanded"]);
}

#[test]
fn a_wrong_server_mac_or_a_zero_exchange_is_refused() {
    let v = vector();
    let mut bad = k(&v, "auth_mac");
    bad[31] ^= 1;
    assert!(rend_keys(
        &k(&v, "dh_yx"),
        &k(&v, "dh_bx"),
        &AUTH,
        &k(&v, "B"),
        &k(&v, "X"),
        &k(&v, "Y"),
        &bad
    )
    .is_none());
    assert!(rend_keys(
        &[0; 32],
        &k(&v, "dh_bx"),
        &AUTH,
        &k(&v, "B"),
        &k(&v, "X"),
        &k(&v, "Y"),
        &k(&v, "auth_mac")
    )
    .is_none());
    assert!(rend_keys(
        &k(&v, "dh_yx"),
        &[0; 32],
        &AUTH,
        &k(&v, "B"),
        &k(&v, "X"),
        &k(&v, "Y"),
        &k(&v, "auth_mac")
    )
    .is_none());
    /* Y swapped for X: the MAC binds which key is whose. */
    assert!(rend_keys(
        &k(&v, "dh_yx"),
        &k(&v, "dh_bx"),
        &AUTH,
        &k(&v, "B"),
        &k(&v, "Y"),
        &k(&v, "X"),
        &k(&v, "auth_mac")
    )
    .is_none());
}

#[test]
fn introduce1_matches_the_reference_byte_for_byte() {
    let v = vector();
    let keys = intro_keys(&k(&v, "dh_bx"), &AUTH, &k(&v, "X"), &k(&v, "B"), &SUB);
    let mut specs = alloc::vec![2u8, 0, 6, 10, 0, 0, 1, 0x23, 0x29, 2, 20];
    specs.extend_from_slice(&[0x53; 20]);
    let cell = introduce1(&AUTH, &k(&v, "X"), &keys, &[0x51; 20], (&[0x52; 32], &specs), None)
        .expect("fits");
    assert_eq!(cell, v["introduce1"]);
    /* 56 cleartext and 190 padded plaintext make 246, plus X and the MAC. */
    assert_eq!(cell.len(), 246 + 64);
}

#[test]
fn introduce1_that_cannot_fit_is_refused() {
    let v = vector();
    let keys = intro_keys(&k(&v, "dh_bx"), &AUTH, &k(&v, "X"), &k(&v, "B"), &SUB);
    assert!(
        introduce1(&AUTH, &k(&v, "X"), &keys, &[1; 20], (&[2; 32], &[0u8; 400]), None).is_none()
    );
}

#[test]
fn acks_and_rendezvous2_are_read_strictly() {
    assert_eq!(introduce_ack(&[0, 0, 0]), Some(0));
    assert_eq!(introduce_ack(&[0, 1, 0]), Some(1));
    assert_eq!(introduce_ack(&[0, 0]), None);
    let mut r = [0u8; 64];
    r[0] = 7;
    r[63] = 9;
    let (y, mac) = rendezvous2(&r).expect("64 bytes");
    assert_eq!((y[0], mac[31]), (7, 9));
    assert!(rendezvous2(&r[..63]).is_none());
}

#[test]
fn link_specifiers_round_trip_through_the_descriptor_reader() {
    let specs = link_specifiers([5, 6, 7, 8], 443, &[9; 20], &[10; 32]);
    assert_eq!(
        crate::onion::desc::intro::link_specifiers(&specs),
        Some(([5, 6, 7, 8], 443, [9; 20], [10; 32]))
    );
}

#[path = "onion_hop_relay_tests.rs"]
mod onion_hop_relay_tests;
#[path = "onion_hop_tests.rs"]
mod onion_hop_tests;

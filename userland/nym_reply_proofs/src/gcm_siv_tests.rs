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

//! net.nym's AES-256-GCM-SIV, the AEAD every gateway message is sealed with,
//! against RFC 8452 Appendix C.2, and `open` refusing anything altered.

extern crate alloc;
use alloc::vec::Vec;

use crate::crypto::gcm_siv::{open, seal};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).filter_map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

const KEY: [u8; 32] = {
    let mut k = [0u8; 32];
    k[0] = 1;
    k
};
const NONCE: [u8; 12] = [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

// Plaintext, AAD, and the ciphertext with its tag, under the C.2 key and
// nonce: lengths short of, at and past a block, and with AAD.
const C2: [(&str, &str, &str); 7] = [
    ("", "", "07f5f4169bbf55a8400cd47ea6fd400f"),
    ("0100000000000000", "", "c2ef328e5c71c83b843122130f7364b761e0b97427e3df28"),
    ("010000000000000000000000", "", "9aab2aeb3faa0a34aea8e2b18ca50da9ae6559e48fd10f6e5c9ca17e"),
    ("01000000000000000000000000000000", "", "85a01b63025ba19b7fd3ddfc033b3e76c9eac6fa700942702e90862383c6c366"),
    (
        "020000000000000000000000000000000200000000000000000000000000000002000000000000000000000000000000",
        "",
        "ab918395a1798bc30fd7bdfb939ad84feed5bda4e46035b06cde37f0bbb8f92f9cf08da389fce4539e251604b48c06792097e82ace80da651b8e6b08ff56283e",
    ),
    ("0200000000000000", "01", "1de22967237a813291213f267e3b452f02d01ae33e4ec854"),
    (
        "0300000000000000000000000000000004000000000000000000000000000000",
        "010000000000000000000000",
        "3b0010eb6f51f3793c8ac6eb462937bc36d9f51e2e5d9f1efaf8caccf01362792ff233b17cdde32f3df2d768114c19ac",
    ),
];

#[test]
fn seal_gives_the_rfc_ciphertext_and_tag() {
    for (pt, aad, want) in C2 {
        assert_eq!(seal(&KEY, &NONCE, &hex(aad), &hex(pt)), hex(want), "plaintext {pt}");
    }
}

#[test]
fn open_returns_the_rfc_plaintext() {
    for (pt, aad, sealed) in C2 {
        assert_eq!(open(&KEY, &NONCE, &hex(aad), &hex(sealed)), Some(hex(pt)), "plaintext {pt}");
    }
}

// Past several blocks and not a multiple of one, with AAD, from an
// independent implementation.
#[test]
fn seal_matches_at_a_hundred_bytes() {
    let key: [u8; 32] = core::array::from_fn(|i| i as u8);
    let nonce: [u8; 12] = core::array::from_fn(|i| i as u8);
    let pt: Vec<u8> = (0..100u32).map(|i| (i * 7 % 256) as u8).collect();
    assert_eq!(seal(&key, &nonce, b"gateway", &pt), hex("af3ae365770a7b7ada234c8583f49461b1b13700b171c87c473d35d45cc09d6573ba647ace21afd11af2cc4d9648ade65dc6d3d1e87d2efa5d9e1ca3b8c4c469f96edcd42faf30f2d27aeba6b1dc0cf0188545e23944c0bae5dc5601cef3ccdc3c826b392fcff7acd5483f5c3ea63e7a702aa268"));
}

#[test]
fn open_refuses_any_flipped_bit() {
    let (_, aad, sealed) = C2[6];
    let (aad, sealed) = (hex(aad), hex(sealed));
    for at in 0..sealed.len() {
        let mut bad = sealed.clone();
        bad[at] ^= 0x80;
        assert_eq!(open(&KEY, &NONCE, &aad, &bad), None, "byte {at}");
    }
    let mut bad_aad = aad.clone();
    bad_aad[0] ^= 1;
    assert_eq!(open(&KEY, &NONCE, &bad_aad, &sealed), None, "the AAD");
    let mut other = NONCE;
    other[11] = 1;
    assert_eq!(open(&KEY, &other, &aad, &sealed), None, "another nonce");
}

#[test]
fn open_refuses_what_is_shorter_than_a_tag() {
    let sealed = hex(C2[0].2);
    for len in 0..sealed.len() {
        assert_eq!(open(&KEY, &NONCE, &[], &sealed[..len]), None, "{len} bytes");
    }
}

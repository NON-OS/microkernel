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

//! P-256 signatures carry the low s, decided on the whole value against
//! (n - 1) / 2, not its top bit (NKA-2026-141).

use crate::crypto::asymmetric::p256::{generate_keypair, sign, verify, Scalar};
use crate::keygen_tests::TURN;

/// (n - 1) / 2 for P-256, big-endian.
const HALF_N: [u8; 32] = [
    0x7F, 0xFF, 0xFF, 0xFF, 0x80, 0x00, 0x00, 0x00, 0x7F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xDE, 0x73, 0x7D, 0x56, 0xD3, 0x8B, 0xCF, 0x42, 0x79, 0xDC, 0xE5, 0x61, 0x7E, 0x31, 0x92, 0xA8,
];

fn plus(mut b: [u8; 32], k: u8) -> [u8; 32] {
    let mut carry = k as u16;
    for x in b.iter_mut().rev() {
        let v = *x as u16 + carry;
        *x = v as u8;
        carry = v >> 8;
    }
    b
}

fn high(b: [u8; 32]) -> u64 {
    Scalar::from_bytes(&b).expect("a scalar below n").ct_is_high()
}

#[test]
fn high_is_exactly_above_half_n() {
    assert_eq!(high(HALF_N), 0);
    assert_eq!(high(plus(HALF_N, 1)), 1);
    assert_eq!(high([0; 32]), 0);
    let mut one = [0u8; 32];
    one[31] = 1;
    assert_eq!(high(one), 0);
    // The window the top bit missed: above (n - 1) / 2, top bit clear.
    let mut top_clear = [0xFF; 32];
    top_clear[0] = 0x7F;
    assert_eq!(high(top_clear), 1);
    let mut top_set = [0u8; 32];
    top_set[0] = 0x80;
    assert_eq!(high(top_set), 1);
}

#[test]
fn every_signature_carries_the_low_s_and_verifies() {
    let _turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
    let (sk, pk) = generate_keypair().expect("a key pair");
    for i in 0u8..32 {
        let hash = [i; 32];
        let sig = sign(&sk, &hash).expect("signs");
        let s: [u8; 32] = sig[32..].try_into().expect("32 bytes");
        assert!(s <= HALF_N, "s high for hash {i}");
        assert!(verify(&pk, &hash, &sig), "hash {i}");
    }
}

/// A `{:?}` of an Ed25519 key pair prints the public half and never the seed.
#[test]
fn ed25519_keypair_debug_hides_the_seed() {
    use crate::crypto::asymmetric::ed25519::KeyPair;
    let seed = [0xA5u8; 32];
    let kp = KeyPair::from_seed(seed);
    let shown = alloc::format!("{:?}", kp);
    assert!(shown.contains("redacted"), "{shown}");
    assert!(!shown.contains("165, 165, 165"), "the seed leaked: {shown}");
    assert!(!alloc::format!("{:?}", kp.private).is_empty());
}

/// A `{:?}` of an RSA private key prints its size and none of its components.
#[test]
fn rsa_private_key_debug_hides_the_components() {
    let (_, sk) = crate::rsa_fixture::key();
    let shown = alloc::format!("{:?}", sk);
    assert!(shown.contains("redacted"), "{shown}");
    assert!(!shown.contains("BigUint") && !shown.contains("limbs"), "a component leaked: {shown}");
}

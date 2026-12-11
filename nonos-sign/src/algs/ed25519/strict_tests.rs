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

//! The verify rule of NKA-2026-169 on signatures a cofactorless verifier
//! without the small-order checks accepts, built from a fixed test key
//! (never a release key), and on the encodings the rule refuses.

use curve25519_dalek::scalar::Scalar;
use sha2::{Digest, Sha512};

use super::encoding::canonical;
use super::keygen::from_seed;
use super::verify::raw;

const SEED: [u8; 32] = [7; 32];
const MSG: &[u8] = b"nonos-sign strict rule";
const IDENTITY: [u8; 32] = {
    let mut e = [0u8; 32];
    e[0] = 1;
    e
};

/// 32 bytes from the hex of a vector.
fn enc(text: &str) -> [u8; 32] {
    let v = hex::decode(text).expect("hex");
    v.try_into().expect("32 bytes")
}

fn wide(parts: &[&[u8]]) -> Scalar {
    let mut h = Sha512::new();
    parts.iter().for_each(|p| h.update(p));
    let out: [u8; 64] = h.finalize().into();
    Scalar::from_bytes_mod_order_wide(&out)
}

fn signature(r: &[u8; 32], s: Scalar) -> Vec<u8> {
    let mut sig = r.to_vec();
    sig.extend_from_slice(&s.to_bytes());
    sig
}

#[test]
fn an_honest_signature_verifies() {
    let key = from_seed(&SEED).expect("test key");
    let sig = <super::Ed25519 as crate::algs::traits::Signer>::sign(&SEED, MSG).expect("sign");
    assert_eq!(raw(&key.pubkey, MSG, &sig).ok(), Some(true));
}

#[test]
fn r_the_identity_is_refused() {
    let key = from_seed(&SEED).expect("test key");
    let h: [u8; 64] = Sha512::digest(SEED).into();
    let mut a = [0u8; 32];
    a.copy_from_slice(&h[..32]);
    a[0] &= 248;
    a[31] &= 127;
    a[31] |= 64;
    let k = wide(&[&IDENTITY, &key.pubkey, MSG]);
    // [k a]B = R + [k]A holds with R the identity.
    let sig = signature(&IDENTITY, k * Scalar::from_bytes_mod_order(a));
    assert_eq!(raw(&key.pubkey, MSG, &sig).ok(), Some(false));
}

#[test]
fn a_the_identity_is_refused() {
    // [0]B = R + [k]A holds with A and R the identity, for any message.
    let sig = signature(&IDENTITY, Scalar::ZERO);
    assert_eq!(raw(&IDENTITY, MSG, &sig).ok(), Some(false));
}

#[test]
fn a_non_canonical_large_order_r_is_refused() {
    let key = from_seed(&SEED).expect("test key");
    let mut sig = <super::Ed25519 as crate::algs::traits::Signer>::sign(&SEED, MSG).expect("sign");
    let r = enc("f0ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f");
    sig[..32].copy_from_slice(&r);
    assert_eq!(raw(&key.pubkey, MSG, &sig).ok(), Some(false));
}

#[test]
fn encodings_follow_the_rule() {
    let ones = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
    let cases = [
        (format!("03{}", "00".repeat(31)), true),
        (format!("f0{ones}7f"), false),
        (format!("01{}", "00".repeat(31)), true),
        (format!("ee{ones}7f"), false),
        (format!("ed{ones}7f"), false),
        (format!("01{}80", "00".repeat(30)), false),
        (format!("ec{ones}7f"), true),
        (format!("ec{ones}ff"), false),
    ];
    for (text, want) in cases {
        assert_eq!(canonical(&enc(&text)), want, "{text}");
    }
}

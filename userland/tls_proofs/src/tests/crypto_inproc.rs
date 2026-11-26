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
//! The in-process primitives (`inproc-crypto`) checked on their own: known
//! answers, and each way a key, a signature or a peer point can be wrong.
//! The handshake proofs reach these only with good inputs, and a P-256 check
//! that always said yes passed every one of them.

use p256::ecdsa::signature::hazmat::PrehashSigner;

use crate::crypto_inproc::{p256, p384, rsa, x25519_public, x25519_shared};

fn hex32(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

// RFC 7748 section 6.1. The shared secret was checked against an independent
// implementation (pyca/cryptography), not copied from memory.
const ALICE: &str = "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a";
const ALICE_PUB: &str = "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a";
const BOB: &str = "5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb";
const BOB_PUB: &str = "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f";
const SHARED: &str = "4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742";

#[test]
fn x25519_gives_the_rfc_7748_answers() {
    let mut public = [0u8; 32];
    x25519_public(&hex32(ALICE), &mut public);
    assert_eq!(public, hex32(ALICE_PUB));
    x25519_public(&hex32(BOB), &mut public);
    assert_eq!(public, hex32(BOB_PUB));
    let (mut ab, mut ba) = ([0u8; 32], [0u8; 32]);
    assert!(x25519_shared(&hex32(ALICE), &hex32(BOB_PUB), &mut ab));
    assert!(x25519_shared(&hex32(BOB), &hex32(ALICE_PUB), &mut ba));
    assert_eq!((ab, ba), (hex32(SHARED), hex32(SHARED)));
}

#[test]
fn x25519_refuses_every_point_that_forces_a_zero_secret_and_leaves_out_alone() {
    // The small-order points of curve25519 in their canonical encodings, and
    // the non-canonical ones that reduce to them (p, p+1): each makes the
    // secret all zero whatever the private key.
    let mut p = [0xffu8; 32];
    p[0] = 0xed;
    p[31] = 0x7f;
    let mut p1 = p;
    p1[0] = 0xee;
    let one = {
        let mut o = [0u8; 32];
        o[0] = 1;
        o
    };
    for (name, peer) in [("zero", [0u8; 32]), ("one", one), ("p", p), ("p+1", p1)] {
        let mut out = [0x5au8; 32];
        assert!(!x25519_shared(&hex32(ALICE), &peer, &mut out), "{name} accepted");
        assert_eq!(out, [0x5au8; 32], "{name}: out written on refusal");
    }
}

#[test]
fn p256_takes_a_good_signature_and_refuses_every_change_to_it() {
    let key = ::p256::ecdsa::SigningKey::from_bytes(&[7u8; 32].into()).unwrap();
    let pk: [u8; 65] = key.verifying_key().to_encoded_point(false).as_bytes().try_into().unwrap();
    let digest = [0x11u8; 32];
    let sig: ::p256::ecdsa::Signature = key.sign_prehash(&digest).unwrap();
    let sig: [u8; 64] = sig.to_bytes().into();
    assert!(p256(&pk, &sig, &digest));
    for bit in [0, 255, 256, 511] {
        let mut bad = sig;
        bad[bit / 8] ^= 1 << (bit % 8);
        assert!(!p256(&pk, &bad, &digest), "signature bit {bit} flipped, accepted");
    }
    let mut other = digest;
    other[31] ^= 1;
    assert!(!p256(&pk, &sig, &other), "another digest accepted");
    let stranger = ::p256::ecdsa::SigningKey::from_bytes(&[8u8; 32].into()).unwrap();
    let theirs: [u8; 65] =
        stranger.verifying_key().to_encoded_point(false).as_bytes().try_into().unwrap();
    assert!(!p256(&theirs, &sig, &digest), "another key accepted");
    // A point off the curve, a wrong tag, r = 0 and s = 0.
    let mut off = pk;
    off[64] ^= 1;
    assert!(!p256(&off, &sig, &digest), "a point off the curve accepted");
    let mut tag = pk;
    tag[0] = 0x05;
    assert!(!p256(&tag, &sig, &digest), "a bad SEC1 tag accepted");
    let mut r0 = sig;
    r0[..32].fill(0);
    assert!(!p256(&pk, &r0, &digest), "r = 0 accepted");
    let mut s0 = sig;
    s0[32..].fill(0);
    assert!(!p256(&pk, &s0, &digest), "s = 0 accepted");
}

#[test]
fn p384_takes_a_good_signature_and_refuses_every_change_to_it() {
    use ::p384::ecdsa::signature::hazmat::PrehashSigner as _;
    let key = ::p384::ecdsa::SigningKey::from_bytes(&[7u8; 48].into()).unwrap();
    let pk: [u8; 97] = key.verifying_key().to_encoded_point(false).as_bytes().try_into().unwrap();
    let digest = [0x22u8; 48];
    let sig: ::p384::ecdsa::Signature = key.sign_prehash(&digest).unwrap();
    let sig: [u8; 96] = sig.to_bytes().as_slice().try_into().unwrap();
    assert!(p384(&pk, &sig, &digest));
    for bit in [0, 383, 384, 767] {
        let mut bad = sig;
        bad[bit / 8] ^= 1 << (bit % 8);
        assert!(!p384(&pk, &bad, &digest), "signature bit {bit} flipped, accepted");
    }
    let mut other = digest;
    other[0] ^= 0x80;
    assert!(!p384(&pk, &sig, &other), "another digest accepted");
    let mut off = pk;
    off[96] ^= 1;
    assert!(!p384(&off, &sig, &digest), "a point off the curve accepted");
    let mut r0 = sig;
    r0[..48].fill(0);
    assert!(!p384(&pk, &r0, &digest), "r = 0 accepted");
}

#[test]
fn rsa_refuses_what_the_pool_frame_could_not_carry_and_keys_that_do_not_parse() {
    let digest = [0u8; 32];
    // Lengths past two bytes are refused before any parse, as the pool's
    // frame would refuse them.
    let long = vec![0u8; 65_536];
    assert!(!rsa(1, 1, &long, &[0u8; 256], &digest));
    assert!(!rsa(1, 1, &[0u8; 16], &long, &digest));
    assert!(!rsa(0, 0, &[], &[], &digest), "empty key and signature");
    assert!(!rsa(0, 0, &[0x30, 0x03, 0x02, 0x01, 0x00], &[0u8; 256], &digest), "not an SPKI");
}

// capsule_crypto's protocol constants, from its own source.
#[allow(dead_code)]
#[path = "../../../capsule_crypto/src/protocol/primitives.rs"]
mod pool_primitives;
#[allow(dead_code)]
#[path = "../../../capsule_crypto/src/protocol/types.rs"]
mod pool_types;

#[test]
fn crypto_inproc_limits_are_the_pools() {
    use crate::crypto_inproc::limits::*;
    use pool_primitives::{P256_VERIFY_BYTES, P384_VERIFY_BYTES, X25519_KEY_BYTES};
    assert_eq!(PAYLOAD_MAX, pool_types::MAX_PAYLOAD_BYTES as usize);
    assert_eq!(P256_INPUT, P256_VERIFY_BYTES);
    assert_eq!(P384_INPUT, P384_VERIFY_BYTES);
    assert_eq!(X25519_KEY, X25519_KEY_BYTES);
    // The two-byte length fields of rsa_verify.rs, and its six fixed bytes
    // (scheme, hash, two lengths) ahead of the key.
    assert_eq!(RSA_FIELD_MAX, u16::MAX as usize);
    assert_eq!(RSA_FIXED, 6);
    // The in-process functions take exactly these sizes (fixed arrays, held
    // to the limits by const asserts in crypto_inproc.rs), as the pool's
    // handlers refuse any other payload length.
    let p256: fn(&[u8; 65], &[u8; 64], &[u8; 32]) -> bool = crate::crypto_inproc::p256;
    let p384: fn(&[u8; 97], &[u8; 96], &[u8; 48]) -> bool = crate::crypto_inproc::p384;
    let _ = (p256, p384);
}

#[test]
fn rsa_is_refused_one_byte_past_each_pool_limit() {
    use crate::crypto_inproc::limits::{PAYLOAD_MAX, RSA_FIELD_MAX, RSA_FIXED};
    // Every in-bounds frame fits the envelope with the largest digest any
    // scheme takes (64 bytes), so the envelope can refuse only what the
    // scheme would refuse anyway: no good signature lies past these limits.
    // The refusals are still made, as the pool makes them.
    const { assert!(RSA_FIXED + 2 * RSA_FIELD_MAX + 64 <= PAYLOAD_MAX) };
    let digest = [0u8; 32];
    assert!(!rsa(1, 1, &vec![0u8; RSA_FIELD_MAX + 1], &[], &digest));
    assert!(!rsa(1, 1, &[], &vec![0u8; RSA_FIELD_MAX + 1], &digest));
    let over = vec![0u8; PAYLOAD_MAX - RSA_FIXED + 1];
    assert!(!rsa(1, 1, &[], &[], &over));
}

/// The pool's rsa_scheme.rs offers SHA-1 (hashid 3) under schemes 0 and 2,
/// for Alpine package indexes and directory authority certificates, and the
/// in-process backend shares that file, so `sha1` is linked here too. The
/// TLS 1.3 handshake never reaches it: every RSA check nonos_tls makes
/// itself, read from its source, names scheme 0 or 1 and a SHA-2 hash id
/// (CertificateVerify 0x0804, 0x0805 and 0x0401; certificate links signed
/// with PKCS#1 SHA-256 or SHA-384, or PSS SHA-256). The callers of the
/// exported `verify_rsa` outside it, capsule_linux's package signatures and
/// capsule_net_anon's TLS 1.2, choose their own schemes and are the pool's
/// existing SHA-1 users; neither builds with `inproc-crypto`.
#[test]
fn no_tls_rsa_check_selects_sha1_or_the_unprefixed_scheme() {
    let sources = [
        include_str!("../../../nonos_tls/src/cert_verify_msg/verify_cert_verify.rs"),
        include_str!("../../../nonos_tls/src/verify_link/link.rs"),
    ];
    let mut seen = Vec::new();
    for src in sources {
        for (at, _) in src.match_indices("verify_rsa::verify_rsa(") {
            let args = &src[at + "verify_rsa::verify_rsa(".len()..];
            let mut it = args.split(',').map(str::trim);
            let scheme: u8 = it.next().unwrap().parse().unwrap();
            let hashid: u8 = it.next().unwrap().parse().unwrap();
            seen.push((scheme, hashid));
        }
    }
    // Three CertificateVerify schemes and three certificate link algorithms.
    assert_eq!(seen.len(), 6, "{seen:?}");
    for (scheme, hashid) in seen {
        assert!(scheme <= 1 && hashid <= 1, "scheme {scheme} hash {hashid} reaches past SHA-2");
    }
}

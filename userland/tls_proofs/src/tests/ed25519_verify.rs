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

//! Ed25519 as nonos_tls checks it, for a CertificateVerify of scheme 0x0807
//! and a certificate signed with id-Ed25519: RFC 8032's vectors, a message
//! longer than the pool's stack frame, a self-signed certificate made by
//! OpenSSL from a fixed seed, and a refusal for every input that is not one.

use crate::verify_ed25519::{spki_key, verify_ed25519};
use ed25519_dalek::{Signer, SigningKey};

fn hex(s: &str) -> Vec<u8> {
    let s: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

/// The 44-byte SubjectPublicKeyInfo of `key` (RFC 8410 section 4).
fn spki(key: &[u8]) -> Vec<u8> {
    let mut s = hex("302a300506032b6570032100");
    s.extend_from_slice(key);
    s
}

fn signer() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

#[test]
fn rfc_8032_tests_1_and_2_check() {
    let pk = hex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
    let sig = hex("e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155
         5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b");
    assert_eq!(verify_ed25519(&spki(&pk), b"", &sig), Ok(true), "test 1");
    let pk = hex("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c");
    let sig = hex("92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da
         085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00");
    assert_eq!(verify_ed25519(&spki(&pk), &[0x72], &sig), Ok(true), "test 2");
    assert_eq!(verify_ed25519(&spki(&pk), &[0x73], &sig), Ok(false), "another message");
}

#[test]
fn a_message_longer_than_the_stack_frame_is_checked() {
    let key = signer();
    let msg: Vec<u8> = (0..4096u32).map(|i| i as u8).collect();
    let sig = key.sign(&msg).to_bytes();
    let spki = spki(key.verifying_key().as_bytes());
    assert_eq!(verify_ed25519(&spki, &msg, &sig), Ok(true));
    let mut other = msg.clone();
    other[4000] ^= 1;
    assert_eq!(verify_ed25519(&spki, &other, &sig), Ok(false));
}

#[test]
fn a_changed_signature_or_key_fails() {
    let key = signer();
    let sig = key.sign(b"signed").to_bytes();
    let good = spki(key.verifying_key().as_bytes());
    for i in [0, 31, 32, 63] {
        let mut bad = sig;
        bad[i] ^= 0x01;
        assert_eq!(verify_ed25519(&good, b"signed", &bad), Ok(false), "byte {i}");
    }
    let other = spki(SigningKey::from_bytes(&[8u8; 32]).verifying_key().as_bytes());
    assert_eq!(verify_ed25519(&other, b"signed", &sig), Ok(false));
}

#[test]
fn only_an_ed25519_key_and_a_64_byte_signature_are_read() {
    let key = signer();
    let sig = key.sign(b"m").to_bytes();
    let good = spki(key.verifying_key().as_bytes());
    assert!(spki_key(&good).is_some());
    let mut x25519 = good.clone();
    x25519[8] = 0x6e;
    assert_eq!(spki_key(&x25519), None, "id-X25519 is not a signing key");
    assert_eq!(spki_key(&good[..43]), None);
    let mut long = good.clone();
    long.push(0);
    assert_eq!(spki_key(&long), None);
    assert_eq!(verify_ed25519(&x25519, b"m", &sig), Ok(false));
    assert_eq!(verify_ed25519(&good, b"m", &sig[..63]), Ok(false));
    let mut sig65 = sig.to_vec();
    sig65.push(0);
    assert_eq!(verify_ed25519(&good, b"m", &sig65), Ok(false));
}

const SELF_SIGNED: &[u8] = include_bytes!("../fixtures/ed25519_self_signed.der");

#[test]
fn an_ed25519_signed_certificate_checks_against_its_signer() {
    use crate::cert_sig_alg::{cert_sig_alg, SigAlg};
    assert!(cert_sig_alg(SELF_SIGNED) == Some(SigAlg::Ed25519));
    let own = crate::cert_spki::cert_spki(SELF_SIGNED).expect("spki");
    assert_eq!(crate::verify_link::verify_link(SELF_SIGNED, own), Ok(true));
    let other = spki(signer().verifying_key().as_bytes());
    assert_eq!(crate::verify_link::verify_link(SELF_SIGNED, &other), Ok(false));
    let mut changed = SELF_SIGNED.to_vec();
    let at = changed.windows(12).position(|w| w == b"ed25519.test").expect("name");
    changed[at] = b'E';
    assert_eq!(crate::verify_link::verify_link(&changed, own), Ok(false));
}

#[test]
fn a_certificate_verify_of_scheme_0x0807_checks() {
    use crate::cert_verify_msg::verify_cert_verify;
    let key = signer();
    for th in [[0x5au8; 32].to_vec(), [0xa5u8; 48].to_vec()] {
        // RFC 8446 4.4.3: 64 spaces, the context string, a zero, the hash.
        let mut signed = vec![0x20u8; 64];
        signed.extend_from_slice(b"TLS 1.3, server CertificateVerify\0");
        signed.extend_from_slice(&th);
        let sig = key.sign(&signed).to_bytes();
        let mut body = vec![0x08, 0x07, 0x00, 0x40];
        body.extend_from_slice(&sig);
        let leaf = leaf_with(key.verifying_key().as_bytes());
        assert_eq!(verify_cert_verify(&leaf, &th, &body), Ok(true), "th {}", th.len());
        let mut wrong = th.clone();
        wrong[0] ^= 1;
        assert_eq!(verify_cert_verify(&leaf, &wrong, &body), Ok(false));
    }
}

/// The fixture certificate with its key swapped for `key`: the signature
/// no longer holds, which a CertificateVerify check does not read.
fn leaf_with(key: &[u8]) -> Vec<u8> {
    let mut leaf = SELF_SIGNED.to_vec();
    let own = crate::cert_spki::cert_spki(SELF_SIGNED).expect("spki").to_vec();
    let at = leaf.windows(own.len()).position(|w| w == own.as_slice()).expect("spki in cert");
    leaf[at + 12..at + 44].copy_from_slice(key);
    leaf
}

/* The pool decodes no payload past its cap, so the framing refuses one
 * before it is sent; its cap is capsule_crypto's own. */
#[cfg(not(feature = "inproc-crypto"))]
#[test]
fn the_framing_caps_a_payload_where_the_pool_does() {
    use nonos_libc::protocol::MAX_PAYLOAD_BYTES;
    assert_eq!(crate::crypto_status::PAYLOAD_MAX, MAX_PAYLOAD_BYTES as usize);
    let key = signer();
    let spki = spki(key.verifying_key().as_bytes());
    let past = vec![0u8; MAX_PAYLOAD_BYTES as usize];
    assert_eq!(verify_ed25519(&spki, &past, &[0u8; 64]), Ok(false));
}

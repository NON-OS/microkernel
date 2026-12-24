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

//! The secret-holding handlers of the pool, run as it runs them: each
//! request frame in, each reply checked against an independent answer
//! (RFC 5869, RFC 4231 and RFC 7748, and pyca/cryptography for the AEADs,
//! sealing and opening).
//! The buffers they wipe are freed inside them, so what is checked here is
//! that wiping left every answer right, including HKDF output lengths that
//! are not whole blocks, where the old code reallocated.

use crate::protocol::{
    Request, HDR_LEN, OP_AES256_GCM_OPEN, OP_AES256_GCM_SEAL, OP_CHACHA20_POLY1305_OPEN,
    OP_CHACHA20_POLY1305_SEAL, OP_HKDF_SHA256, OP_HMAC_SHA256, OP_X25519_PUBLIC, OP_X25519_SHARED,
};
use crate::server::handlers::*;

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

/// The status and body of a reply.
fn answer(reply: &[u8]) -> (i32, &[u8]) {
    let status = i32::from_le_bytes(reply[HDR_LEN..HDR_LEN + 4].try_into().unwrap());
    (status, &reply[HDR_LEN + 4..])
}

fn req(op: u16, payload: &[u8]) -> Request<'_> {
    Request { op, flags: 0, request_id: 1, payload }
}

fn hkdf(out_len: u16, salt: &[u8], ikm: &[u8], info: &[u8]) -> Vec<u8> {
    let mut p = out_len.to_le_bytes().to_vec();
    for part in [salt, ikm, info] {
        p.extend_from_slice(&(part.len() as u16).to_le_bytes());
    }
    for part in [salt, ikm, info] {
        p.extend_from_slice(part);
    }
    let reply = hkdf_sha256::hkdf_sha256(req(OP_HKDF_SHA256, &p));
    let (status, body) = answer(&reply);
    assert_eq!(status, 0);
    body.to_vec()
}

#[test]
fn hkdf_gives_rfc_5869_and_every_length_up_to_two_blocks() {
    let ikm = [0x0bu8; 22];
    let salt: Vec<u8> = (0u8..13).collect();
    let info: Vec<u8> = (0xf0u8..0xfa).collect();
    // RFC 5869 test case 1, 42 bytes: one whole block and part of a second.
    let okm =
        "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865";
    assert_eq!(hkdf(42, &salt, &ikm, &info), hex(okm));
    // Test case 3: no salt, no info.
    let okm3 =
        "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8";
    assert_eq!(hkdf(42, &[], &ikm, &[]), hex(okm3));
    // Every shorter length is the same stream cut short (HKDF defining
    // property), checked at each length up to 64 against the 64-byte output
    // pyca/cryptography gives.
    let full = hex("3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865b4b0a85a993b89b9b65683d60f0106d28fff039d0b6f");
    for n in 1..=64u16 {
        assert_eq!(hkdf(n, &salt, &ikm, &info), full[..n as usize], "length {n}");
    }
}

#[test]
fn hmac_gives_rfc_4231_for_a_short_and_an_over_long_key() {
    let mac = |key: &[u8], msg: &[u8]| {
        let mut p = (key.len() as u32).to_le_bytes().to_vec();
        p.extend_from_slice(key);
        p.extend_from_slice(msg);
        let reply = hmac_sha256::hmac_sha256(req(OP_HMAC_SHA256, &p));
        let (status, body) = answer(&reply);
        assert_eq!(status, 0);
        body.to_vec()
    };
    // RFC 4231 test cases 1 and 6.
    assert_eq!(
        mac(&[0x0b; 20], b"Hi There"),
        hex("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
    );
    assert_eq!(
        mac(&[0xaa; 131], b"Test Using Larger Than Block-Size Key - Hash Key First"),
        hex("60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54")
    );
}

#[test]
fn x25519_handlers_give_rfc_7748_and_refuse_a_zero_secret() {
    let alice = hex("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let bob_pub = hex("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f");
    let reply = x25519_public::x25519_public(req(OP_X25519_PUBLIC, &alice));
    assert_eq!(
        answer(&reply),
        (0, &hex("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a")[..])
    );
    let shared = [&alice[..], &bob_pub[..]].concat();
    let reply = x25519_shared::x25519_shared(req(OP_X25519_SHARED, &shared));
    assert_eq!(
        answer(&reply),
        (0, &hex("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742")[..])
    );
    let zero = [&alice[..], &[0u8; 32][..]].concat();
    let reply = x25519_shared::x25519_shared(req(OP_X25519_SHARED, &zero));
    assert_eq!(answer(&reply).1, &[] as &[u8], "no secret on refusal");
    assert_ne!(answer(&reply).0, 0);
}

/// "the plaintext, opened" under key 0..32, nonce 0..12 and aad "head",
/// sealed by pyca/cryptography: the ciphertext and its tag.
const CHACHA_SEALED: &str =
    "fd936d20597bc429d9f75a8bec312e0cb915dc82353f5ea9be7b2ab387bc4b480822f7e61d";
const AES_SEALED: &str =
    "336ab33bb589a372e335f2f3c5c55802f3b3e95194640c9bcc965fa4c81566aea1d1fd5994";

#[test]
fn both_aeads_open_what_an_independent_seal_made_and_refuse_a_flipped_bit() {
    let key: Vec<u8> = (0u8..32).collect();
    let nonce: Vec<u8> = (0u8..12).collect();
    let aad = b"head";
    let plaintext = b"the plaintext, opened";
    for (op, sealed) in
        [(OP_CHACHA20_POLY1305_OPEN, CHACHA_SEALED), (OP_AES256_GCM_OPEN, AES_SEALED)]
    {
        let open = |ct: &[u8]| {
            let mut p = [&key[..], &nonce[..], &(aad.len() as u32).to_le_bytes()[..], aad].concat();
            p.extend_from_slice(ct);
            let r = req(op, &p);
            if op == OP_AES256_GCM_OPEN {
                aes256_gcm_open::aes256_gcm_open(r)
            } else {
                chacha20_poly1305_open::chacha20_poly1305_open(r)
            }
        };
        let ct = hex(sealed);
        assert_eq!(answer(&open(&ct)), (0, &plaintext[..]), "op {op}");
        let mut bad = ct.clone();
        bad[0] ^= 1;
        let reply = open(&bad);
        assert_ne!(answer(&reply).0, 0, "op {op}");
        assert_eq!(answer(&reply).1, &[] as &[u8]);
    }
}

#[test]
fn both_aeads_seal_as_an_independent_seal_does_and_refuse_an_all_zero_nonce() {
    let key: Vec<u8> = (0u8..32).collect();
    let aad = b"head";
    let plaintext = b"the plaintext, opened";
    for (op, sealed) in
        [(OP_CHACHA20_POLY1305_SEAL, CHACHA_SEALED), (OP_AES256_GCM_SEAL, AES_SEALED)]
    {
        let seal = |nonce: &[u8]| {
            let mut p = [&key[..], nonce, &(aad.len() as u32).to_le_bytes()[..], aad].concat();
            p.extend_from_slice(plaintext);
            let r = req(op, &p);
            if op == OP_AES256_GCM_SEAL {
                aes256_gcm_seal::aes256_gcm_seal(r)
            } else {
                chacha20_poly1305_seal::chacha20_poly1305_seal(r)
            }
        };
        let nonce: Vec<u8> = (0u8..12).collect();
        assert_eq!(answer(&seal(&nonce)), (0, &hex(sealed)[..]), "op {op}");
        let reply = seal(&[0u8; 12]);
        assert_ne!(answer(&reply).0, 0, "op {op}");
        assert_eq!(answer(&reply).1, &[] as &[u8]);
    }
}

#[test]
fn wipe_zeroes_every_byte_and_the_hkdf_tail_is_zero_before_truncation() {
    let mut buf = [0xa5u8; 77];
    crate::server::wipe::wipe(&mut buf);
    assert!(buf.iter().all(|&b| b == 0));
    // The HKDF handler cuts its output after zeroing the tail; the source
    // must keep that order, or a truncated tail is freed with key in it.
    let src = include_str!("../../capsule_crypto/src/server/handlers/hkdf_sha256.rs");
    let zero = src.find("wipe(&mut out[out_len..]);").expect("tail wipe gone");
    let cut = src.find("out.truncate(out_len);").expect("truncate gone");
    assert!(zero < cut);
    // And the runner wipes the request and the reply once it is sent.
    let runner = include_str!("../../capsule_crypto/src/server/runner.rs");
    let sent = runner.find("ipc_send(KERNEL_REPLY_ENDPOINT").unwrap();
    for wipe in ["wipe(&mut buf[..n]);", "wipe(&mut resp);"] {
        assert!(runner.find(wipe).is_some_and(|at| at > sent), "{wipe} not after the send");
    }
}

/// Ed25519 as RFC 8032 gives it, and held strict: a public key or an R of
/// small order checks every message under the cofactorless equation, so
/// the handler refuses it rather than vouch for what nobody signed.
#[test]
fn ed25519_verifies_rfc_8032_and_refuses_a_small_order_key() {
    use crate::protocol::{EBADMSG, OP_ED25519_VERIFY};
    let verify = |pk: &[u8], sig: &[u8], msg: &[u8]| {
        let payload = [pk, sig, msg].concat();
        answer(&ed25519_verify::ed25519_verify(req(OP_ED25519_VERIFY, &payload))).0
    };
    // RFC 8032 section 7.1, test 1: the empty message.
    let pk = hex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
    let sig = hex(concat!(
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155",
        "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
    ));
    assert_eq!(verify(&pk, &sig, b""), 0);
    assert_eq!(verify(&pk, &sig, b"x"), EBADMSG);
    // The identity as the key and as R, with S = 0: the lenient equation
    // holds for any message at all.
    let mut identity = [0u8; 32];
    identity[0] = 1;
    let weak_sig = [identity.as_slice(), &[0u8; 32]].concat();
    for msg in [&b""[..], b"pay the bearer", &[0xAB; 300]] {
        assert_eq!(verify(&identity, &weak_sig, msg), EBADMSG, "{msg:?}");
    }
}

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
//! The crypto pool request decoder and the handlers that hold secrets, on
//! requests nobody vouched for. Nothing panics. Every reply is one whole
//! frame: the pool magic and version, the op of the handler, the flags and
//! id of the request, a payload length that is the rest of the frame, and a
//! status that is 0 or an errno. And whatever an AEAD seals under a key,
//! nonce and associated data, it opens again under the same to the same
//! plaintext.

#![no_main]

use capsule_crypto_proofs::protocol::{
    decode_request, Request, HDR_LEN, OP_AES256_GCM_OPEN, OP_AES256_GCM_SEAL,
    OP_CHACHA20_POLY1305_OPEN, OP_CHACHA20_POLY1305_SEAL, OP_ED25519_VERIFY, OP_HKDF_SHA256,
    OP_HMAC_SHA256, OP_X25519_PUBLIC, OP_X25519_SHARED,
};
use capsule_crypto_proofs::server::handlers::{
    aes256_gcm_open::aes256_gcm_open, aes256_gcm_seal::aes256_gcm_seal,
    chacha20_poly1305_open::chacha20_poly1305_open, chacha20_poly1305_seal::chacha20_poly1305_seal,
    ed25519_verify::ed25519_verify, hkdf_sha256::hkdf_sha256, hmac_sha256::hmac_sha256,
    x25519_public::x25519_public, x25519_shared::x25519_shared,
};
use libfuzzer_sys::fuzz_target;

type Handler = fn(Request<'_>) -> Vec<u8>;

const HANDLERS: [(u16, Handler); 9] = [
    (OP_CHACHA20_POLY1305_SEAL, chacha20_poly1305_seal),
    (OP_CHACHA20_POLY1305_OPEN, chacha20_poly1305_open),
    (OP_AES256_GCM_SEAL, aes256_gcm_seal),
    (OP_AES256_GCM_OPEN, aes256_gcm_open),
    (OP_ED25519_VERIFY, ed25519_verify),
    (OP_HMAC_SHA256, hmac_sha256),
    (OP_HKDF_SHA256, hkdf_sha256),
    (OP_X25519_PUBLIC, x25519_public),
    (OP_X25519_SHARED, x25519_shared),
];

fn word16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn word32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// The status and body of a reply, once it is checked to be one whole frame.
fn reply<'a>(r: &'a [u8], op: u16, req: &Request<'_>) -> (i32, &'a [u8]) {
    assert!(r.len() >= HDR_LEN + 4, "a reply of {} bytes", r.len());
    assert_eq!(word32(r, 0), 0x4E4F_4358, "the pool magic");
    assert_eq!(word16(r, 4), 1, "the pool version");
    assert_eq!(word16(r, 6), op, "the op of the handler");
    assert_eq!(word16(r, 8), req.flags, "the flags of the request");
    assert_eq!(word32(r, 12), req.request_id, "the id of the request");
    assert_eq!(word32(r, 16) as usize, r.len() - HDR_LEN, "a payload length past the frame");
    let status = word32(r, HDR_LEN) as i32;
    assert!(status <= 0, "status {status}");
    (status, &r[HDR_LEN + 4..])
}

fuzz_target!(|data: &[u8]| {
    let Ok(req) = decode_request(data) else { return };
    let (op, handle) = HANDLERS[req.op as usize % HANDLERS.len()];
    let sealed = handle(req);
    let (status, body) = reply(&sealed, op, &req);
    // A seal that succeeded opens again: the same key, nonce and associated
    // data, its ciphertext in place of the plaintext it sealed.
    let open: Handler = match op {
        OP_CHACHA20_POLY1305_SEAL => chacha20_poly1305_open,
        OP_AES256_GCM_SEAL => aes256_gcm_open,
        _ => return,
    };
    if status != 0 {
        return;
    }
    let plain = body.len() - 16;
    let head = req.payload.len() - plain;
    let mut payload = req.payload[..head].to_vec();
    payload.extend_from_slice(body);
    let again =
        Request { op: op + 1, flags: req.flags, request_id: req.request_id, payload: &payload };
    let opened = open(again);
    let (status, back) = reply(&opened, op + 1, &again);
    assert_eq!(status, 0, "a sealed message did not open");
    assert_eq!(back, &req.payload[head..], "it opened to another plaintext");
});

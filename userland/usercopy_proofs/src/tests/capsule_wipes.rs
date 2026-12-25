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

// The requests the kernel's crypto client sends the capsule
// (src/security/crypto_capsule/client): the body a keyed call builds and
// the encoded request are each wiped, and read all zero after, once sent,
// whether the capsule answered, refused or was gone; the key was in the
// request.

use crate::crypto::take_wipes;
use crate::security::crypto_capsule::client::{
    chacha20_poly1305_open, chacha20_poly1305_seal, hmac_sha256, x25519_shared,
};
use crate::security::crypto_capsule::error::CryptoCapsuleError;
use crate::services::lifecycle::transport::{answer, asked, refuse};

const KEY: [u8; 32] = [0x6B; 32];

fn holds(request: &[u8], secret: &[u8]) -> bool {
    request.windows(secret.len()).any(|w| w == secret)
}

#[test]
fn the_inbox_replies_come_to_is_the_crypto_one() {
    assert_eq!(crate::crypto_capsule::reply_inbox(), "endpoint.4294967300");
}

#[test]
fn an_hmac_request_wipes_its_body_and_the_request() {
    for (status, tag) in [(0, Ok([0x11; 32])), (-13, Err(CryptoCapsuleError::AccessDenied))] {
        answer(status, &[0x11; 32]);
        take_wipes();
        assert_eq!(hmac_sha256(&KEY, b"data"), tag);
        // The request, then the body: four bytes of length, the key, the data.
        assert_eq!(take_wipes(), (2, 4 + 32 + 4, true), "status {status}");
        assert!(holds(&asked(), &KEY));
    }
    refuse();
    take_wipes();
    assert_eq!(hmac_sha256(&KEY, b"data"), Err(CryptoCapsuleError::Dead));
    assert_eq!(take_wipes(), (2, 4 + 32 + 4, true), "a capsule gone");
}

#[test]
fn a_shared_value_request_wipes_its_body_and_the_request() {
    for (status, shared) in [(0, Ok([0x22; 32])), (-22, Err(CryptoCapsuleError::InvalidArgument))] {
        answer(status, &[0x22; 32]);
        take_wipes();
        assert_eq!(x25519_shared(&KEY, &[0x50; 32]), shared);
        assert_eq!(take_wipes(), (2, 64, true), "status {status}");
        assert!(holds(&asked(), &KEY));
    }
}

#[test]
fn a_seal_and_an_open_wipe_their_body_and_the_request() {
    let nonce = [0x4E; 12];
    // The body, wiped once the request is built from it, then the request:
    // the header, then the key, the nonce, four bytes of AAD length, the AAD
    // and the text.
    answer(0, &[0x33; 5 + 16]);
    take_wipes();
    assert_eq!(chacha20_poly1305_seal(&KEY, &nonce, b"aad", b"plain"), Ok(vec![0x33; 21]));
    let sent = asked();
    assert_eq!(take_wipes(), (2, sent.len(), true));
    assert_eq!(&sent[sent.len() - (32 + 12 + 4 + 3 + 5)..][..32], &KEY);

    answer(-74, &[]);
    take_wipes();
    assert_eq!(
        chacha20_poly1305_open(&KEY, &nonce, b"aad", &[0x33; 5]),
        Err(CryptoCapsuleError::OversizedRequest)
    );
    assert_eq!(take_wipes().0, 0, "a text shorter than its tag is refused before a request");
    take_wipes();
    assert_eq!(
        chacha20_poly1305_open(&KEY, &nonce, b"aad", &[0x33; 21]),
        Err(CryptoCapsuleError::AuthFailure)
    );
    let sent = asked();
    assert_eq!(take_wipes(), (2, sent.len(), true));
    assert_eq!(&sent[sent.len() - (32 + 12 + 4 + 3 + 21)..][..32], &KEY);
}

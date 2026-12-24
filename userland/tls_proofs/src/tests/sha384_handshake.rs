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

//! A whole handshake over TLS_AES_256_GCM_SHA384 against the fake server:
//! the CertificateVerify signed over a 48-byte transcript hash, both
//! Finished messages over SHA-384, and application records each way under
//! AES-256-GCM. The CertificateVerify content carries the 48-byte hash
//! whole, and a hash of any other length is refused.

use super::fake_server::Wire;
use crate::stream::connect_unauthenticated;

/// The curl-shaped hello, which offers the suite, with no chain to check.
fn common(wire: &mut Wire) -> crate::stream::Stream {
    crate::stream::open(wire, b"relay.example", None, None, false).expect("handshake")
}

#[test]
fn a_handshake_over_aes_256_and_sha384_completes_and_carries_data() {
    let mut wire = Wire::new();
    wire.suite = 0x1302;
    let mut stream = common(&mut wire);
    let app = wire.app.clone().expect("the server's keys");
    assert_eq!(app.suite, 0x1302);
    assert_eq!(app.client_secret().len(), 48);

    wire.send_record(23, b"from the server");
    assert_eq!(stream.read(&mut wire).expect("read"), b"from the server");

    let before = wire.from_client.len();
    stream.write_all(&mut wire, b"from the client").expect("write");
    let record = &wire.from_client[before..];
    let plain = crate::record_open::open(0x1302, &app.client_key, &app.client_iv, 0, record)
        .expect("sealed under the client's AES-256 key");
    assert_eq!(&plain[..15], b"from the client");
}

// Tor's link offers ChaCha20 and AES-128 alone; a server that answers with
// the suite it was not offered is refused, as RFC 8446 4.1.3 has it.
#[test]
fn a_suite_the_hello_did_not_offer_is_refused() {
    let mut wire = Wire::new();
    wire.suite = 0x1302;
    assert!(connect_unauthenticated(&mut wire, b"relay.example").is_err());
    for suite in [0x1301, 0x1303] {
        let mut wire = Wire::new();
        wire.suite = suite;
        assert!(connect_unauthenticated(&mut wire, b"relay.example").is_ok(), "{suite:#06x}");
    }
}

#[test]
fn a_certificate_verify_over_the_wrong_hash_length_is_refused_not_cut() {
    let leaf = [0u8; 4];
    for len in [0usize, 20, 31, 33, 47, 49, 64] {
        let th = vec![7u8; len];
        let got = crate::cert_verify_msg::verify_cert_verify(&leaf, &th, &[4, 3, 0, 0]);
        assert_eq!(got, Ok(false), "a {len}-byte transcript hash");
    }
}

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

//! Bytes off the wire: record framing never panics and every record it
//! frames ends inside the input; the server hello's key share is read
//! without a panic whatever the handshake bytes are. The same bytes as
//! application records, raw and sealed under real keys in records of the
//! size and inner type they ask: the reader never panics, opens only what
//! was sealed for it, stops at the first record that does not open, and
//! reads the same fed in two parts as whole.

#![no_main]

use libfuzzer_sys::fuzz_target;
use tls_proofs::app_reader::AppReader;
use tls_proofs::hostile_flight::server;
use tls_proofs::{inner_plain, record_frame, record_seal, server_hello};

fuzz_target!(|data: &[u8]| {
    let mut at = 0;
    while let Some((_, end)) = record_frame::record_at(data, at) {
        assert!(at + 5 <= end && end <= data.len());
        at = end;
    }
    let _ = server_hello::key_share(data);
    let keys = &server().keys;
    let mut raw = AppReader::new();
    raw.feed(keys, data);
    assert!(raw.plaintext().len() <= data.len());
    let [size, inner, flip, body @ ..] = data else { return };
    let mut wire = Vec::new();
    let mut want = Vec::new();
    let chunk = usize::from(*size) * 64 + 1;
    for (seq, part) in body.chunks(chunk).enumerate() {
        let sealed = record_seal::seal(
            keys.suite,
            &keys.server_key,
            &keys.server_iv,
            seq as u64,
            *inner,
            part,
        );
        wire.extend(sealed.expect("a record seals"));
        /* What RFC 8446 5.4 reads back: the last byte that is not zero is
        the type, so a record sealed with type zero is typed by its body. */
        let plain = [part, &[*inner]].concat();
        if let Some((body, record_frame::APPLICATION_DATA)) = inner_plain::split(&plain) {
            want.extend_from_slice(body);
        }
    }
    let at = usize::from(*flip) * 7 % wire.len().max(1);
    let flipped = *flip & 1 == 1 && !wire.is_empty();
    if flipped {
        wire[at] ^= 0x01;
    }
    let mut whole = AppReader::new();
    whole.feed(keys, &wire);
    let mut parts = AppReader::new();
    parts.feed(keys, &wire[..at]);
    parts.feed(keys, &wire);
    assert_eq!(parts.plaintext(), whole.plaintext(), "read in parts at {at}");
    if flipped {
        assert!(want.starts_with(whole.plaintext()), "a damaged record was believed");
    } else {
        assert_eq!(whole.plaintext(), &want[..], "sealed records read back");
        assert!(!whole.is_broken());
    }
});

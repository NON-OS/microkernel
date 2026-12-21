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

//! A binary frame from the gateway is opened only whole, flagged encrypted
//! and sealed under the shared key, and only a pushed mix message is taken.

use crate::crypto::gcm_siv::seal;
use crate::gateway_binary::kinds::{HEADER_BYTES, NONCE_BYTES};
use crate::gateway_binary::parse::parse_blob;
use crate::gateway_binary::response::is_pushed_message;

const KEY: [u8; 32] = [0x4b; 32];
const NONCE: [u8; NONCE_BYTES] = [9; NONCE_BYTES];

fn frame(kind: u8, flag: u8, key: &[u8; 32], body: &[u8]) -> Vec<u8> {
    [&[kind, flag][..], &NONCE, &seal(key, &NONCE, &[], body)].concat()
}

#[test]
fn a_sealed_frame_opens_to_its_kind_nonce_and_body() {
    let got = parse_blob(&frame(1, 1, &KEY, b"mix message"), &KEY).expect("opens");
    assert_eq!((got.kind, got.nonce, got.plaintext.as_slice()), (1, NONCE, &b"mix message"[..]));
}

#[test]
fn a_frame_short_unflagged_or_under_another_key_is_refused() {
    let good = frame(1, 1, &KEY, b"x");
    for len in 0..HEADER_BYTES + NONCE_BYTES + 16 {
        assert!(parse_blob(&good[..len.min(good.len())], &KEY).is_none(), "{len} bytes");
    }
    assert!(parse_blob(&frame(1, 0, &KEY, b"x"), &KEY).is_none(), "not flagged encrypted");
    assert!(parse_blob(&frame(1, 1, &[0x4c; 32], b"x"), &KEY).is_none(), "another key");
    let mut moved = good.clone();
    moved[HEADER_BYTES] ^= 1;
    assert!(parse_blob(&moved, &KEY).is_none(), "another nonce");
}

#[test]
fn only_a_pushed_mix_message_is_taken() {
    assert!(is_pushed_message(1));
    assert!((0..=255u8).filter(|&k| is_pushed_message(k)).eq([1]));
}

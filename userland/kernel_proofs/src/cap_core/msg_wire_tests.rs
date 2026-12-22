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

//! The wire form of an IPC message (core::msg_wire): every length from 0
//! to MSG_BYTES goes through decode and encode unchanged, the words are
//! little-endian, bytes past the length read as zero, a longer buffer is
//! refused, a length field past MSG_BYTES never reads past the words, and
//! a message is 64 bytes, as the surface page publishes.

use super::core_rule::ipc::{Msg, MSG_WORDS};
use super::core_rule::msg_wire::{decode, encode, MSG_BYTES};

fn bytes(seed: u64, n: usize) -> Vec<u8> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (s >> 56) as u8
        })
        .collect()
}

#[test]
fn every_length_goes_through_unchanged() {
    for seed in 0..64 {
        for n in 0..=MSG_BYTES {
            let b = bytes(seed, n);
            let msg = decode(&b).unwrap();
            assert_eq!(msg.len as usize, n);
            let (out, len) = encode(&msg);
            assert_eq!((&out[..len], len), (&b[..], n));
            assert!(out[n..].iter().all(|&x| x == 0), "nothing past the length");
        }
    }
}

#[test]
fn words_are_little_endian() {
    let mut b = [0u8; 9];
    b[0] = 0x01;
    b[1] = 0x02;
    b[8] = 0xFF;
    let msg = decode(&b).unwrap();
    assert_eq!(msg.words[0], 0x0201);
    assert_eq!(msg.words[1], 0xFF);
    assert!(msg.words[2..].iter().all(|&w| w == 0));
}

#[test]
fn a_buffer_past_the_message_is_refused() {
    assert_eq!(decode(&[0u8; MSG_BYTES + 1]), None);
    assert_eq!(decode(&[]).map(|m| m.len), Some(0));
}

#[test]
fn a_length_field_past_the_words_is_clamped() {
    let msg = Msg { words: [u64::MAX; MSG_WORDS], len: 200 };
    let (out, len) = encode(&msg);
    assert_eq!(len, MSG_BYTES);
    assert!(out.iter().all(|&x| x == 0xFF));
}

#[test]
fn a_message_is_the_64_bytes_the_abi_publishes() {
    assert_eq!(MSG_BYTES, 64);
    assert_eq!(decode(&[7u8; 64]).map(|m| m.len), Some(64));
    assert_eq!(decode(&[7u8; 65]), None);
}

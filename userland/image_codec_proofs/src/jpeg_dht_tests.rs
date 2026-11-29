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

//! A DHT segment whose BITS count more codes of one length than that length
//! has room for (NKA-2026-043). The published input, one class with
//! BITS[1] = 255, made the table builder's u8 counter wrap; with overflow
//! checks that is a panic, and without them the next store ran off the
//! end of the code-size table. Either way the codec capsule exited. Such a
//! table is refused now, through decode_sized and through the toolkit's
//! parse_dht, which the progressive path calls too.

use crate::decode_sized::decode_sized;
use crate::protocol::OP_DECODE_JPEG;
use nonos_toolkit::image::jpeg::dht::{parse_dht, HuffmanTable, MAX_HT};

/// The published input as its finding describes it: SOI, SOF0 for one 8x8 component, a DHT of class
/// 0 id 0 with `count` codes of length 1 and `count` zero values, and EOI.
fn image(count: u8) -> Vec<u8> {
    let mut out = vec![0xff, 0xd8];
    out.extend_from_slice(&[0xff, 0xc0, 0, 11, 8, 0, 8, 0, 8, 1, 1, 0x11, 0]);
    out.extend_from_slice(&dht(&[(1, count)]));
    out.extend_from_slice(&[0xff, 0xd9]);
    out
}

/// A DHT marker segment, class 0 id 0, with `(length, count)` codes.
fn dht(lengths: &[(usize, u8)]) -> Vec<u8> {
    let body = segment(lengths);
    let mut out = vec![0xff, 0xc4];
    out.extend_from_slice(&((body.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(&body);
    out
}

/// The DHT payload parse_dht reads: Tc/Th, BITS[1..=16], then the values.
fn segment(lengths: &[(usize, u8)]) -> Vec<u8> {
    let mut bits = [0u8; 16];
    for (l, n) in lengths {
        bits[l - 1] = *n;
    }
    let total: usize = bits.iter().map(|b| *b as usize).sum();
    let mut out = vec![0x00];
    out.extend_from_slice(&bits);
    out.extend(core::iter::repeat_n(0u8, total));
    out
}

fn parse(lengths: &[(usize, u8)]) -> bool {
    let mut dc: [HuffmanTable; MAX_HT] = core::array::from_fn(|_| HuffmanTable::new());
    let mut ac: [HuffmanTable; MAX_HT] = core::array::from_fn(|_| HuffmanTable::new());
    let seg = segment(lengths);
    std::panic::catch_unwind(move || parse_dht(&seg, &mut dc, &mut ac).is_ok())
        .expect("parse_dht panicked")
}

#[test]
fn the_published_input_is_refused_without_a_panic() {
    let img = image(255);
    let r = std::panic::catch_unwind(|| decode_sized(OP_DECODE_JPEG, &img).is_err());
    assert!(r.expect("decode_sized panicked"), "an impossible table decoded");
}

#[test]
fn a_length_with_more_codes_than_it_has_room_for_is_refused() {
    // Length l has room for 2^l codes less those taken by shorter ones.
    assert!(!parse(&[(1, 3)]));
    assert!(!parse(&[(1, 254)]));
    assert!(!parse(&[(1, 1), (2, 3)]));
    assert!(!parse(&[(3, 9)]));
    assert!(!parse(&[(2, 4), (3, 1)]));
}

#[test]
fn a_table_that_fits_its_code_space_is_kept() {
    assert!(parse(&[(1, 2)]));
    assert!(parse(&[(1, 1), (2, 1), (3, 2)]));
    assert!(parse(&[(8, 255)]));
    // The standard luminance DC table.
    assert!(parse(&[(2, 1), (3, 5), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1), (9, 1)]));
}

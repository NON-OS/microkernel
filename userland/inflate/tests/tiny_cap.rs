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

//! The fast loop of a block writes two literals at a time once it has
//! `SLACK` bytes of room. Under a cap smaller than that there is no such
//! room, and the slow path takes the block: a member decoded after its
//! package has filled all but a byte of its bound ends short, it does not
//! write past its buffer.

use nonos_inflate::{raw_partial, End};

/// A fixed-Huffman block of literals, more than 15 bytes of deflate input.
const FIXED: &[u8] = &[
    0x0b, 0xc9, 0x48, 0x55, 0x28, 0x2c, 0xcd, 0x4c, 0xce, 0x56, 0x48, 0x2a, 0xca, 0x2f, 0xcf, 0x53,
    0x48, 0xcb, 0xaf, 0x50, 0xc8, 0x2a, 0xcd, 0x2d, 0x28, 0x56, 0xc8, 0x2f, 0x4b, 0x2d, 0x52, 0x28,
    0x01, 0x4a, 0xe7, 0x24, 0x56, 0x55, 0x2a, 0xa4, 0xe4, 0xa7, 0xeb, 0x28, 0x24, 0xa6, 0x27, 0x66,
    0xe6, 0x29, 0x24, 0xe6, 0xa5, 0x40, 0x58, 0x7a, 0x00,
];
const TEXT: &[u8] = b"The quick brown fox jumps over the lazy dog, again and again.";

#[test]
fn a_cap_under_the_slack_ends_short_and_writes_nothing_past_it() {
    for cap in [0usize, 1, 2, 16, 273] {
        let got = raw_partial(FIXED, cap);
        assert!(got.end != End::Complete || cap >= TEXT.len(), "cap {cap} finished");
        assert!(got.out.len() <= cap, "cap {cap} gave {} bytes", got.out.len());
        assert_eq!(&got.out[..], &TEXT[..got.out.len()], "cap {cap}");
    }
}

#[test]
fn the_same_block_with_room_decodes_whole() {
    let got = raw_partial(FIXED, 1 << 16);
    assert!(got.end == End::Complete);
    assert_eq!(&got.out[..], TEXT);
}

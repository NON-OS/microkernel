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

//! Keccak-256 of the prover's Merkle trees and transcripts: the published
//! vectors, and, over every length from 0 to three blocks and random contents,
//! the same bytes as the loop form of Keccak-f[1600] it replaced, kept here as
//! the reference (theta, rho by the offset table, pi by the lane table, chi).

use crate::crypto::stark::hash::keccak256;

#[rustfmt::skip]
const RC: [u64; 24] = [
    0x0000000000000001, 0x0000000000008082, 0x800000000000808a, 0x8000000080008000,
    0x000000000000808b, 0x0000000080000001, 0x8000000080008081, 0x8000000000008009,
    0x000000000000008a, 0x0000000000000088, 0x0000000080008009, 0x000000008000000a,
    0x000000008000808b, 0x800000000000008b, 0x8000000000008089, 0x8000000000008003,
    0x8000000000008002, 0x8000000000000080, 0x000000000000800a, 0x800000008000000a,
    0x8000000080008081, 0x8000000000008080, 0x0000000080000001, 0x8000000080008008,
];
const RHO: [u32; 24] =
    [1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 2, 14, 27, 41, 56, 8, 25, 43, 62, 18, 39, 61, 20, 44];
const PI: [usize; 24] =
    [10, 7, 11, 17, 18, 3, 5, 16, 8, 21, 24, 4, 15, 23, 19, 13, 12, 2, 20, 14, 22, 9, 6, 1];

fn reference_f(s: &mut [u64; 25]) {
    for rc in RC {
        let c: [u64; 5] =
            core::array::from_fn(|x| s[x] ^ s[x + 5] ^ s[x + 10] ^ s[x + 15] ^ s[x + 20]);
        for x in 0..5 {
            for y in 0..5 {
                s[y * 5 + x] ^= c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            }
        }
        let mut cur = s[1];
        for i in 0..24 {
            let t = s[PI[i]];
            s[PI[i]] = cur.rotate_left(RHO[i]);
            cur = t;
        }
        for y in 0..5 {
            let t: [u64; 5] = core::array::from_fn(|x| s[y * 5 + x]);
            for x in 0..5 {
                s[y * 5 + x] = t[x] ^ (!t[(x + 1) % 5] & t[(x + 2) % 5]);
            }
        }
        s[0] ^= rc;
    }
}

fn reference(data: &[u8]) -> [u8; 32] {
    let mut buf = data.to_vec();
    buf.push(0x01);
    while !buf.len().is_multiple_of(136) {
        buf.push(0);
    }
    *buf.last_mut().unwrap() |= 0x80;
    let mut s = [0u64; 25];
    for block in buf.chunks_exact(136) {
        for (i, b) in block.iter().enumerate() {
            s[i / 8] ^= u64::from(*b) << (8 * (i % 8));
        }
        reference_f(&mut s);
    }
    core::array::from_fn(|i| (s[i / 8] >> (8 * (i % 8))) as u8)
}

fn hex(h: [u8; 32]) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn the_published_vectors() {
    assert_eq!(
        hex(keccak256(b"")),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
    assert_eq!(
        hex(keccak256(b"abc")),
        "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
    );
    assert_eq!(
        hex(reference(b"abc")),
        "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
    );
}

#[test]
fn every_length_to_three_blocks_matches_the_loop_form() {
    let mut s = 0x243F_6A88_85A3_08D3u64;
    for len in 0..=3 * 136 + 1 {
        for _ in 0..4 {
            let data: Vec<u8> = (0..len)
                .map(|_| {
                    s ^= s << 13;
                    s ^= s >> 7;
                    s ^= s << 17;
                    s as u8
                })
                .collect();
            assert_eq!(keccak256(&data), reference(&data), "length {len}");
        }
    }
}

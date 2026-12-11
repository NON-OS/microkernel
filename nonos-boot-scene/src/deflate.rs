// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! DEFLATE with the fixed Huffman codes and greedy LZ77 matching, enough to
//! keep the goldens small: a frame is mostly runs of one colour and rows
//! repeating the row above. The host uses it to pack the mark tile.

use alloc::vec;
use alloc::vec::Vec;

const WINDOW: usize = 32_768;
const MAX_LEN: usize = 258;
const LEN_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEN_EXTRA: [u8; 29] =
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

struct Bits {
    out: Vec<u8>,
    acc: u64,
    n: u32,
}

impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.acc |= (v as u64) << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    /// A Huffman code, sent most significant bit first.
    fn code(&mut self, code: u32, n: u32) {
        self.put(code.reverse_bits() >> (32 - n), n);
    }
    fn symbol(&mut self, s: u32) {
        match s {
            0..=143 => self.code(0x30 + s, 8),
            144..=255 => self.code(0x190 + s - 144, 9),
            256..=279 => self.code(s - 256, 7),
            _ => self.code(0xC0 + s - 280, 8),
        }
    }
}

fn slot(base: &[u16], v: usize) -> usize {
    base.iter().rposition(|&b| b as usize <= v).expect("in range")
}

/// The raw DEFLATE stream of `data`, one fixed Huffman block.
pub fn deflate(data: &[u8]) -> Vec<u8> {
    let mut b = Bits { out: Vec::new(), acc: 0, n: 0 };
    b.put(0b011, 3);
    let mut head = vec![usize::MAX; 1 << 15];
    let mut prev = vec![usize::MAX; data.len()];
    let hash = |i: usize| {
        ((data[i] as usize) << 10 ^ (data[i + 1] as usize) << 5 ^ data[i + 2] as usize) & 0x7FFF
    };
    let mut i = 0;
    while i < data.len() {
        let (mut best, mut at) = (0, 0);
        if i + 3 <= data.len() {
            let mut c = head[hash(i)];
            for _ in 0..32 {
                if c == usize::MAX || i - c > WINDOW {
                    break;
                }
                let n = (0..MAX_LEN.min(data.len() - i))
                    .take_while(|&k| data[c + k] == data[i + k])
                    .count();
                if n > best {
                    (best, at) = (n, i - c);
                }
                c = prev[c];
            }
        }
        let step = if best >= 3 { best } else { 1 };
        for k in i..(i + step).min(data.len().saturating_sub(2)) {
            prev[k] = head[hash(k)];
            head[hash(k)] = k;
        }
        if best >= 3 {
            let l = slot(&LEN_BASE, best);
            b.symbol(257 + l as u32);
            b.put((best - LEN_BASE[l] as usize) as u32, LEN_EXTRA[l] as u32);
            let d = slot(&DIST_BASE, at);
            b.code(d as u32, 5);
            b.put((at - DIST_BASE[d] as usize) as u32, DIST_EXTRA[d] as u32);
        } else {
            b.symbol(data[i] as u32);
        }
        i += step;
    }
    b.symbol(256);
    b.put(0, 7);
    b.out
}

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

//! Over many random names and bytes: a name written into a query reads back
//! the same, and reading names from noise stays within every limit.

use alloc::vec::Vec;

use super::name;
use crate::dns::HDR_LEN;

fn xorshift(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

/// A name laid into a query by the encoder of the capsule reads back as the
/// same labels, lowercased.
#[test]
fn a_name_written_into_a_query_reads_back_the_same() {
    const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-";
    let mut s = 0xD15C_0001u32;
    for _ in 0..50_000 {
        let labels: Vec<alloc::string::String> = (0..1 + xorshift(&mut s) % 6)
            .map(|_| {
                let len = 1 + (xorshift(&mut s) % 40) as usize;
                (0..len).map(|_| CHARS[xorshift(&mut s) as usize % CHARS.len()] as char).collect()
            })
            .collect();
        let dotted = labels.join(".");
        let mut q = [0u8; 512];
        let Ok(len) = crate::dns::build_a_query(7, &dotted, &mut q) else { continue };
        let Ok((read, end)) = crate::dns::read_name(&q[..len], HDR_LEN) else {
            panic!("{dotted} reads back")
        };
        assert_eq!(read.wire(), name(&dotted.to_ascii_lowercase()).as_slice());
        assert_eq!(end, len - 4, "the name ends where the type begins");
    }
}

/// Over random bytes and random starting points the reader never panics,
/// ends inside the message, and yields only names within the limits.
#[test]
fn reading_names_from_noise_stays_within_every_limit() {
    let mut s = 0x0DD5_0EEDu32;
    for _ in 0..100_000 {
        let len = (xorshift(&mut s) % 160) as usize;
        let m: Vec<u8> = (0..len)
            .map(|_| match xorshift(&mut s) % 4 {
                0 => 0xC0 | (xorshift(&mut s) % 2) as u8,
                1 => (xorshift(&mut s) % 8) as u8,
                _ => xorshift(&mut s) as u8,
            })
            .collect();
        let start = if len == 0 { 0 } else { xorshift(&mut s) as usize % len };
        if let Ok((n, end)) = crate::dns::read_name(&m, start) {
            assert!(end > start && end <= m.len());
            let w = n.wire();
            assert!(w.len() <= 255 && w.last() == Some(&0));
            let mut at = 0;
            while w[at] != 0 {
                assert!(w[at] <= 63, "a label longer than 63");
                at += 1 + w[at] as usize;
            }
            assert_eq!(at + 1, w.len());
        }
    }
}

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
//! Splitting content into the lines a diff compares.

extern crate alloc;

use alloc::vec::Vec;

/// The lines of `content`, each with its newline. The last keeps none when
/// the content does not end in one, so a line that gained or lost its final
/// newline compares as changed, as it does in git.
pub fn split_lines(content: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut start = 0usize;
    for (i, b) in content.iter().enumerate() {
        if *b == b'\n' {
            out.push(&content[start..=i]);
            start = i + 1;
        }
    }
    if start < content.len() {
        out.push(&content[start..]);
    }
    out
}

/// Number each distinct line, so the diff compares small integers. Lines of
/// both sides share one numbering.
pub fn intern<'a>(a: &[&'a [u8]], b: &[&'a [u8]]) -> (Vec<u32>, Vec<u32>) {
    let mut seen: Vec<(u64, &'a [u8], u32)> = Vec::new();
    let left = number(a, &mut seen);
    let right = number(b, &mut seen);
    (left, right)
}

fn number<'a>(lines: &[&'a [u8]], seen: &mut Vec<(u64, &'a [u8], u32)>) -> Vec<u32> {
    lines
        .iter()
        .map(|line| {
            let h = hash(line);
            // Sorted by hash, so a lookup is a binary search; equal hashes
            // are told apart by the bytes.
            let mut at = seen.partition_point(|(sh, _, _)| *sh < h);
            while at < seen.len() && seen[at].0 == h {
                if seen[at].1 == *line {
                    return seen[at].2;
                }
                at += 1;
            }
            let id = next_id(seen);
            seen.insert(at, (h, *line, id));
            id
        })
        .collect()
}

fn next_id(seen: &[(u64, &[u8], u32)]) -> u32 {
    seen.len() as u32
}

/// FNV-1a: only to spread lines over the sorted table, never for identity.
fn hash(line: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in line {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

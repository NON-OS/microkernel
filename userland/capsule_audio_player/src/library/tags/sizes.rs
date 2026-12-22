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
//! The byte forms an ID3v2 tag writes its lengths in, plain and
//! "syncsafe", and unsynchronisation undone, for the tag's walk and a
//! frame's copy.

extern crate alloc;
use alloc::vec::Vec;

/// Skips the extended header: in 2.3 its size (plain) leaves out its own four
/// bytes, in 2.4 its size (syncsafe) counts them.
pub(super) fn extended_len(body: &[u8], ver: u8) -> usize {
    let Some(b) = body.get(..4) else {
        return body.len();
    };
    let n = if ver == 3 { u64::from(be(b)) + 4 } else { u64::from(syncsafe(b)) };
    usize::try_from(n).unwrap_or(usize::MAX)
}

pub(super) fn be(b: &[u8]) -> u32 {
    b.iter().fold(0u32, |n, &x| (n << 8) | u32::from(x))
}

pub(super) fn syncsafe(b: &[u8]) -> u32 {
    b.iter().fold(0u32, |n, &x| (n << 7) | u32::from(x & 0x7F))
}

/// A 2.4 frame size: syncsafe, unless a high bit says a tagger wrote it plain.
pub(super) fn frame_size24(b: &[u8]) -> u32 {
    if b.iter().any(|&x| x & 0x80 != 0) {
        be(b)
    } else {
        syncsafe(b)
    }
}

/// Undoes unsynchronisation: drops each 0x00 that follows a 0xFF.
pub(super) fn resync(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut after_ff = false;
    for &b in raw {
        if !(after_ff && b == 0) {
            out.push(b);
        }
        after_ff = b == 0xFF;
    }
    out
}

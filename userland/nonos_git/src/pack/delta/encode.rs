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

//! Making a delta: the instructions that rebuild a target from a base.
//!
//! The base is indexed by a hash of each 16-byte block at a block boundary
//! (at most `MAX_CHAIN` offsets kept per hash, so a base of one repeated
//! block costs no more than any other). The target is scanned a byte at a
//! time: where its next 16 bytes hash to an indexed block that matches, the
//! match is grown forwards as far as the bytes agree and backwards into the
//! bytes not yet emitted, and the longest found is a copy; bytes no copy
//! covers are inserted. Any delta `apply` reads back is valid; this one is
//! not the bytes git's would be, only an equally valid encoding, checked by
//! round trip here and by git's own index-pack in the tests.

extern crate alloc;

use alloc::vec::Vec;

const BLOCK: usize = 16;
/// Offsets kept per hash, as git's own encoder bounds its buckets.
const MAX_CHAIN: usize = 64;
/// The largest run one copy instruction names without a third size byte
/// set: the format's 0x10000, written as size zero.
const MAX_COPY: usize = 0x1_0000;
/// An insert instruction carries at most 127 literal bytes.
const MAX_INSERT: usize = 0x7f;

fn hash(block: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in block {
        h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    h
}

fn varint(mut n: usize, out: &mut Vec<u8>) {
    while n >= 0x80 {
        out.push((n as u8 & 0x7f) | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

fn insert(bytes: &[u8], out: &mut Vec<u8>) {
    for chunk in bytes.chunks(MAX_INSERT) {
        out.push(chunk.len() as u8);
        out.extend_from_slice(chunk);
    }
}

fn copy(mut offset: usize, mut len: usize, out: &mut Vec<u8>) {
    while len > 0 {
        let n = len.min(MAX_COPY);
        let at = out.len();
        out.push(0x80);
        for i in 0..4 {
            let byte = (offset >> (i * 8)) as u8;
            if byte != 0 {
                out[at] |= 1 << i;
                out.push(byte);
            }
        }
        // 0x10000 is written as no size bytes at all.
        if n != MAX_COPY {
            for i in 0..3 {
                let byte = (n >> (i * 8)) as u8;
                if byte != 0 {
                    out[at] |= 0x10 << i;
                    out.push(byte);
                }
            }
        }
        offset += n;
        len -= n;
    }
}

/// A delta that rebuilds `target` from `base`, or None when it would be
/// longer than `max` bytes (or a base offset would not fit the format's
/// four bytes). The work is bounded by `MAX_CHAIN` candidates per target
/// byte.
pub fn encode(base: &[u8], target: &[u8], max: usize) -> Option<Vec<u8>> {
    if u32::try_from(base.len()).is_err() {
        return None;
    }
    let mut index: Vec<(u32, u32)> = Vec::with_capacity(base.len() / BLOCK);
    let mut at = 0;
    while at + BLOCK <= base.len() {
        index.push((hash(&base[at..at + BLOCK]), at as u32));
        at += BLOCK;
    }
    // Sorted by hash, the latest offsets first within one, then cut to
    // MAX_CHAIN per hash.
    index.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    let mut kept: Vec<(u32, u32)> = Vec::with_capacity(index.len());
    for (i, e) in index.iter().enumerate() {
        let run = kept.iter().rev().take_while(|k| k.0 == e.0).count();
        if i == 0 || run < MAX_CHAIN {
            kept.push(*e);
        }
    }

    let mut out = Vec::new();
    varint(base.len(), &mut out);
    varint(target.len(), &mut out);
    let mut pending = 0; // first target byte not yet emitted
    let mut pos = 0;
    while pos + BLOCK <= target.len() {
        let h = hash(&target[pos..pos + BLOCK]);
        let first = kept.partition_point(|k| k.0 < h);
        let mut best: Option<(usize, usize, usize)> = None; // (base at, target at, len)
        for &(kh, off) in &kept[first..] {
            if kh != h {
                break;
            }
            let off = off as usize;
            if base[off..off + BLOCK] != target[pos..pos + BLOCK] {
                continue;
            }
            let mut len = BLOCK;
            while off + len < base.len()
                && pos + len < target.len()
                && base[off + len] == target[pos + len]
            {
                len += 1;
            }
            let mut back = 0;
            while back < off
                && back < pos - pending
                && base[off - back - 1] == target[pos - back - 1]
            {
                back += 1;
            }
            if best.is_none_or(|(_, _, l)| len + back > l) {
                best = Some((off - back, pos - back, len + back));
            }
        }
        match best {
            Some((from, start, len)) => {
                insert(&target[pending..start], &mut out);
                copy(from, len, &mut out);
                pos = start + len;
                pending = pos;
                if out.len() > max {
                    return None;
                }
            }
            None => pos += 1,
        }
    }
    insert(&target[pending..], &mut out);
    (out.len() <= max).then_some(out)
}

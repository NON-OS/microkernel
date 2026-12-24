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
//! Looking an object up in a pack index.

use crate::oid::ObjectId;

use super::super::window::Window;

const HEADER: usize = 8;
const FANOUT: usize = 256 * 4;
const ID_LEN: usize = 20;

fn be32(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at + 4)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// The offset `id` sits at in the pack this index describes.
pub fn lookup(idx: &[u8], id: &ObjectId) -> Option<u64> {
    lookup_in(idx, id)
}

/// `lookup`, reading only what it needs of the index: its header and
/// fanout, the ids sharing `id`'s first byte, and the one offset (and its
/// 64-bit entry, for a pack past 2 GiB).
///
/// The first byte of the id picks a range out of the fanout, and the search
/// covers only that range. Ids inside it are sorted, so this is a binary
/// search over at most the objects sharing that first byte. An index whose
/// fanout runs backwards, or whose tables do not fit it, finds nothing.
pub fn lookup_in<W: Window + ?Sized>(idx: &W, id: &ObjectId) -> Option<u64> {
    let head = idx.window(0, HEADER + FANOUT).ok()?;
    if head.len() < HEADER + FANOUT || head[..4] != [0xFF, 0x74, 0x4F, 0x63] {
        return None;
    }
    if be32(&head, 4)? != 2 {
        return None;
    }
    let first = usize::from(id.as_bytes()[0]);
    let start = if first == 0 { 0 } else { be32(&head, HEADER + (first - 1) * 4)? as usize };
    let end = be32(&head, HEADER + first * 4)? as usize;
    let total = be32(&head, HEADER + 255 * 4)? as usize;
    if start > end || end > total || !holds(idx, total) {
        return None;
    }
    let ids_at = (HEADER + FANOUT) as u64;
    let ids = idx.window(ids_at + (start * ID_LEN) as u64, (end - start) * ID_LEN).ok()?;
    if ids.len() != (end - start) * ID_LEN {
        return None;
    }
    let mut lo = 0;
    let mut hi = end - start;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let candidate = &ids[mid * ID_LEN..(mid + 1) * ID_LEN];
        match candidate.cmp(id.as_bytes().as_slice()) {
            core::cmp::Ordering::Less => lo = mid + 1,
            core::cmp::Ordering::Greater => hi = mid,
            core::cmp::Ordering::Equal => return offset(idx, total, start + mid),
        }
    }
    None
}

/// Whether the index is long enough for the `total` entries its fanout
/// claims: their ids, checksums and offsets, and the two trailing digests.
/// The claim is the file's own, so it is held to the file by reading the
/// last byte it needs before a window sized by it is asked for.
fn holds<W: Window + ?Sized>(idx: &W, total: usize) -> bool {
    let tables = (total as u64).checked_mul(ID_LEN as u64 + 4 + 4);
    let last = tables.and_then(|t| t.checked_add((HEADER + FANOUT + 2 * ID_LEN) as u64 - 1));
    last.is_some_and(|at| idx.window(at, 1).is_ok_and(|b| b.len() == 1))
}

/// The offset of entry `n`: 31 bits in the offset table, or with the top
/// bit set, an index into the 64-bit table that follows it.
fn offset<W: Window + ?Sized>(idx: &W, total: usize, n: usize) -> Option<u64> {
    let offsets_at = (HEADER + FANOUT) as u64 + (total as u64) * (ID_LEN as u64 + 4);
    let raw = idx.window(offsets_at + (n as u64) * 4, 4).ok()?;
    let small = be32(&raw, 0)?;
    if small & 0x8000_0000 == 0 {
        return Some(u64::from(small));
    }
    let large_at = offsets_at + (total as u64) * 4 + u64::from(small & 0x7FFF_FFFF) * 8;
    let big = idx.window(large_at, 8).ok()?;
    Some(u64::from_be_bytes(big.get(..8)?.try_into().ok()?))
}

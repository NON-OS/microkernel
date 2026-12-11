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
//! Which blocks of a model file a direct read covers, pure:
//! capsule_tide_proofs::direct_blocks. The file is read and checked in whole
//! blocks of BLOCK bytes from its start, the last one short; a read covers
//! the blocks its range touches, at most what the read surface holds.

/// A block: what one digest covers, and a whole number of sectors.
pub const BLOCK: u64 = 1 << 20;
/// The read surface, the ceiling of the kernel for one lend: four blocks.
pub const SURFACE: u64 = 4 << 20;

/// The blocks of a `len`-byte file.
pub fn blocks(len: u64) -> u64 {
    len.div_ceil(BLOCK)
}

/// Block the bytes of `i` in a `len`-byte file: (offset, length).
pub fn block_span(i: u64, len: u64) -> (u64, u64) {
    let at = i.saturating_mul(BLOCK).min(len);
    (at, BLOCK.min(len - at))
}

/// The blocks a read of `want` bytes at `offset` covers in a `len`-byte
/// file, as (first, count), the count at most what the surface holds; None
/// at or past the end of the file, or for nothing wanted.
pub fn cover(offset: u64, want: u64, len: u64) -> Option<(u64, u64)> {
    if want == 0 || offset >= len {
        return None;
    }
    let end = offset.saturating_add(want).min(len);
    let first = offset / BLOCK;
    let last = (end - 1) / BLOCK;
    Some((first, (last - first + 1).min(SURFACE / BLOCK)))
}

/// The file bytes `count` blocks from `first` hold: (offset, length).
pub fn run_span(first: u64, count: u64, len: u64) -> (u64, u64) {
    let (at, _) = block_span(first, len);
    let end = first.saturating_add(count).saturating_mul(BLOCK).min(len);
    (at, end - at)
}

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

//! Which bytes of a loader region one `MkInstallSource` call reads, from the
//! offset and length the caller names. Pure, so kernel_proofs holds it by path.

/// One transfer at most; the caller loops. Bounds the kernel-side copy so a
/// single call cannot hold the CPU for a hundred megabytes.
pub(crate) const MAX_CHUNK: u64 = 1 << 20;

/// The bytes one call reads: physical `start` to `last`, both inside the
/// region, `len` of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Chunk {
    pub start: u64,
    pub last: u64,
    pub len: u64,
}

/// Why a read names no bytes of the region.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SpanRefusal {
    /// The offset lies past the end of the region.
    PastEnd,
    /// The chunk would run past the top of the physical address space.
    Wraps,
}

/// The chunk a read of `out_len` bytes at `offset` takes from the region of
/// `size` bytes at physical `base`: at most MAX_CHUNK and never past the end
/// of the region. None at the end of the region or for an empty read.
pub(crate) fn span(
    base: u64,
    size: u64,
    offset: u64,
    out_len: u64,
) -> Result<Option<Chunk>, SpanRefusal> {
    if offset > size {
        return Err(SpanRefusal::PastEnd);
    }
    let len = (size - offset).min(out_len).min(MAX_CHUNK);
    if len == 0 {
        return Ok(None);
    }
    let start = base.checked_add(offset).ok_or(SpanRefusal::Wraps)?;
    let last = start.checked_add(len - 1).ok_or(SpanRefusal::Wraps)?;
    Ok(Some(Chunk { start, last, len }))
}

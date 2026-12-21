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

//! The arithmetic of `MkToolchainRead` (adr/0024), pure, so `kernel_proofs`
//! holds it: which ranges are served, which bytes of which chunk land where
//! in the answer, and which sectors of the partition hold a run of bytes of
//! a bundle. Every sum is checked; one that passes 64 bits refuses.

use core::ops::Range;

/// The most bytes one call reads.
pub(crate) const MAX_READ: u64 = 1 << 20;
/// The body is checked in chunks of this size, `nonos_toolchain_bundle::CHUNK`.
pub(crate) const CHUNK: u64 = 65_536;
/// The sector the GPT counts in.
pub(crate) const SECTOR: u64 = 512;
/// The most sectors one disk read asks for: 32 KiB, what the USB stick
/// driver takes, the least of the drivers.
pub(crate) const STEP: u64 = 64;

/// Bytes `offset..offset + len` of a body `body_len` long, or None for
/// EINVAL: nothing asked, more than `MAX_READ`, or a range that leaves the
/// body or 64 bits.
pub(crate) fn range(body_len: u64, offset: u64, len: u64) -> Option<Range<u64>> {
    if len == 0 || len > MAX_READ {
        return None;
    }
    let end = offset.checked_add(len)?;
    (end <= body_len).then_some(offset..end)
}

/// The chunks a range touches, each checked whole.
pub(crate) fn chunks(want: &Range<u64>) -> Range<u64> {
    want.start / CHUNK..want.end.div_ceil(CHUNK)
}

/// What one chunk gives a read: its bytes `from..to`, landing at `at` in
/// the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Piece {
    pub(crate) chunk: u64,
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) at: usize,
}

/// The piece of chunk `chunk` in a read of `want`, None when the chunk
/// does not touch it.
pub(crate) fn piece(want: &Range<u64>, chunk: u64) -> Option<Piece> {
    let start = chunk.checked_mul(CHUNK)?;
    let end = start.checked_add(CHUNK)?;
    let lo = want.start.max(start);
    let hi = want.end.min(end);
    if lo >= hi {
        return None;
    }
    Some(Piece {
        chunk,
        from: usize::try_from(lo - start).ok()?,
        to: usize::try_from(hi - start).ok()?,
        at: usize::try_from(lo - want.start).ok()?,
    })
}

/// The sectors that hold a run: the first, the bytes of it before the
/// run, and how many cover the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) lba: u64,
    pub(crate) skip: usize,
    pub(crate) sectors: u64,
}

/// Where bytes `run` of a bundle `start` bytes into a partition of
/// `sectors` from `first` lie. None for an empty run, one that leaves the
/// partition, or a sum past 64 bits.
pub(crate) fn place(first: u64, sectors: u64, start: u64, run: &Range<u64>) -> Option<Place> {
    if run.start >= run.end {
        return None;
    }
    let from = start.checked_add(run.start)?;
    let to = start.checked_add(run.end)?;
    if to > sectors.checked_mul(SECTOR)? {
        return None;
    }
    let lead = from / SECTOR;
    Some(Place {
        lba: first.checked_add(lead)?,
        skip: usize::try_from(from % SECTOR).ok()?,
        sectors: to.div_ceil(SECTOR) - lead,
    })
}

/// The bytes of a disk step that belong to the run: the step holds bytes
/// `got` of the sectors read, the run is `skip..skip + len` of them. The
/// answer counts from the start of the step; empty when they do not meet.
pub(crate) fn keep(skip: usize, len: usize, got: &Range<usize>) -> Option<Range<usize>> {
    let lo = skip.max(got.start);
    let hi = skip.checked_add(len)?.min(got.end);
    Some(if lo < hi { lo - got.start..hi - got.start } else { 0..0 })
}

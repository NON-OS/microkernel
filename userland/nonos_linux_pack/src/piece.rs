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

//! A piece of a file larger than one pack holds: which piece it is, where
//! in the whole file it starts, and the whole file length and digest,
//! which every piece of it names alike. A reader puts the whole together
//! from the packs that hold its pieces, each piece served through its own
//! the digests of the entry, so a piece is checked as any file is.

use crate::format::{u16_at, u32_at, u64_at, DIGEST_LEN, MAX_WHOLE, PAGE, PIECE_LEN};
use crate::refused::Refused;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub number: u16,
    pub count: u16,
    /// Where the piece starts in the whole file: on a page.
    pub at: u64,
    pub whole: u64,
    /// The first bytes of the BLAKE3 of the whole file: what names it, as a
    /// whole file digest names it.
    pub id: [u8; DIGEST_LEN],
}

impl Piece {
    /// Whether a piece of `len` bytes can be this one: the first starts the
    /// file, each but the last is whole pages, and the last ends it.
    pub fn holds(&self, len: u64) -> bool {
        let last = self.number + 1 == self.count;
        let end = self.at.checked_add(len);
        self.count >= 2
            && self.number < self.count
            && (self.number == 0) == (self.at == 0)
            && self.at.is_multiple_of(PAGE as u64)
            && self.whole <= MAX_WHOLE
            && len > 0
            && match last {
                true => end == Some(self.whole),
                false => len.is_multiple_of(PAGE as u64) && end.is_some_and(|e| e < self.whole),
            }
    }

    /// The page of the whole file this piece starts on.
    pub fn first_page(&self) -> usize {
        (self.at / PAGE as u64) as usize
    }
}

/// The record at `r`, its entry index and its piece.
pub fn read(r: &[u8]) -> Result<(usize, Piece), Refused> {
    if r[40..PIECE_LEN].iter().any(|b| *b != 0) {
        return Err(Refused::Layout);
    }
    let mut id = [0u8; DIGEST_LEN];
    id.copy_from_slice(&r[24..24 + DIGEST_LEN]);
    let piece = Piece {
        number: u16_at(r, 4),
        count: u16_at(r, 6),
        at: u64_at(r, 8),
        whole: u64_at(r, 16),
        id,
    };
    Ok((u32_at(r, 0) as usize, piece))
}

/// The record for entry `entry`, as `read` takes it back.
pub fn write(out: &mut [u8], entry: usize, p: &Piece) {
    out[0..4].copy_from_slice(&(entry as u32).to_le_bytes());
    out[4..6].copy_from_slice(&p.number.to_le_bytes());
    out[6..8].copy_from_slice(&p.count.to_le_bytes());
    out[8..16].copy_from_slice(&p.at.to_le_bytes());
    out[16..24].copy_from_slice(&p.whole.to_le_bytes());
    out[24..24 + DIGEST_LEN].copy_from_slice(&p.id);
}

/// The piece of Entry `i` in the table `head[at.0..at.1]`, found by binary
/// search: layout.rs holds the table to strictly rising entries.
pub fn of(head: &[u8], at: (usize, usize), i: usize) -> Result<Option<Piece>, Refused> {
    let (mut lo, mut hi) = (0, (at.1 - at.0) / PIECE_LEN);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let (entry, piece) = read(&head[at.0 + mid * PIECE_LEN..][..PIECE_LEN])?;
        match entry.cmp(&i) {
            core::cmp::Ordering::Less => lo = mid + 1,
            core::cmp::Ordering::Greater => hi = mid,
            core::cmp::Ordering::Equal => return Ok(Some(piece)),
        }
    }
    Ok(None)
}

/// The table names entries strictly in order, each one the pack has, so
/// `of` finds every piece and no entry has two.
pub fn rising(head: &[u8], at: (usize, usize), count: usize) -> Result<(), Refused> {
    let mut last = None;
    for r in head[at.0..at.1].chunks_exact(PIECE_LEN) {
        let (entry, _) = read(r)?;
        if entry >= count || last.is_some_and(|l| l >= entry) {
            return Err(Refused::Layout);
        }
        last = Some(entry);
    }
    Ok(())
}

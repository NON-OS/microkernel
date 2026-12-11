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

//! RECEIPT, op 4: a sealed hardware receipt (hwreport_seal) handed to fetch
//! to carry once the person has approved its digest on the console.
//!
//!   4 RECEIPT  total u32 | offset u32 | chunk  -> digest[32] on the last
//!
//! Chunks come in order, each at most CHUNK_MAX, the whole at most
//! RECEIPT_MAX. STATUS with the digest says how the carrying went.

use alloc::vec::Vec;

use super::ops::CHUNK_MAX;
use crate::MAX_BYTES;

pub const RECEIPT: u16 = 4;
pub const RECEIPT_HEAD: usize = 8;
/// A receipt is a report and a quote; no larger than a container.
pub const RECEIPT_MAX: usize = MAX_BYTES;

pub struct Chunk<'a> {
    pub total: u32,
    pub offset: u32,
    pub chunk: &'a [u8],
}

impl<'a> Chunk<'a> {
    pub fn encode(&self) -> Vec<u8> {
        [&self.total.to_le_bytes()[..], &self.offset.to_le_bytes(), self.chunk].concat()
    }

    /// `None` for a short head, an empty or oversized chunk, a total over
    /// RECEIPT_MAX, or a chunk that runs past the total.
    pub fn decode(b: &'a [u8]) -> Option<Chunk<'a>> {
        let word = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
        let (total, offset) = (word(0)?, word(4)?);
        let chunk = b.get(RECEIPT_HEAD..)?;
        let end = (offset as usize).checked_add(chunk.len())?;
        if chunk.is_empty() || chunk.len() > CHUNK_MAX || total as usize > RECEIPT_MAX {
            return None;
        }
        (end <= total as usize).then_some(Chunk { total, offset, chunk })
    }

    pub fn last(&self) -> bool {
        (self.offset as usize).checked_add(self.chunk.len()) == Some(self.total as usize)
    }
}

/// Every RECEIPT body for `bundle`, in order; none for one over RECEIPT_MAX.
pub fn receipt_bodies(bundle: &[u8]) -> Vec<Vec<u8>> {
    let Some(total) = u32::try_from(bundle.len()).ok().filter(|_| bundle.len() <= RECEIPT_MAX)
    else {
        return Vec::new();
    };
    let at =
        |i: usize| i.checked_mul(CHUNK_MAX).and_then(|n| u32::try_from(n).ok()).unwrap_or(total);
    let chunk = |(i, chunk)| Chunk { total, offset: at(i), chunk }.encode();
    bundle.chunks(CHUNK_MAX).enumerate().map(chunk).collect()
}

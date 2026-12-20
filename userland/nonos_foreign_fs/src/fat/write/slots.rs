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

//! A directory as its 32-byte slots, each with the byte offset it lives at,
//! so the writer can find an entry and its long-name pieces, and a run of
//! free slots.

use alloc::vec;
use alloc::vec::Vec;

use super::super::boot::Root;
use super::super::chain::chain;
use super::super::dirent::{step, Entry, Pieces, Step};
use super::super::volume::Fat;
use crate::fold::same;
use crate::{FsError, Sectors};

pub(super) const MOST: usize = 65_536;

pub(super) struct Slots {
    pub raw: Vec<u8>,
    /// The byte offset of each slot.
    pub at: Vec<u64>,
    /// The clusters of a directory kept in a chain; None for a fixed root.
    pub chain: Option<Vec<u32>>,
}

/// The slots of the directory at `first`; 0 is the root.
pub(super) fn slots<S: Sectors>(fat: &mut Fat<S>, first: u32) -> Result<Slots, FsError> {
    let start = match (first, fat.geo.root) {
        (0, Root::Fixed { offset, entries }) => {
            let mut raw = vec![0u8; entries as usize * 32];
            fat.bytes(offset, &mut raw)?;
            let at = (0..entries as u64).map(|i| offset + 32 * i).collect();
            return Ok(Slots { raw, at, chain: None });
        }
        (0, Root::Chain(c)) => c,
        (c, _) => c,
    };
    let cl = fat.geo.cluster_bytes as usize;
    let (clusters, ended) = chain(fat, start, (MOST * 32).div_ceil(cl))?;
    if !ended {
        return Err(FsError::Corrupt("directory past 65536 entries"));
    }
    let mut raw = vec![0u8; clusters.len() * cl];
    let mut at = Vec::with_capacity(raw.len() / 32);
    for (i, &c) in clusters.iter().enumerate() {
        let base = fat.cluster_offset(c);
        fat.bytes(base, &mut raw[i * cl..(i + 1) * cl])?;
        at.extend((0..cl as u64 / 32).map(|k| base + 32 * k));
    }
    Ok(Slots { raw, at, chain: Some(clusters) })
}

impl Slots {
    /// The entry named `name`, its short slot and its first slot.
    pub fn find(&self, name: &str, wide: bool) -> Option<(Entry, usize, usize)> {
        let mut p = Pieces::default();
        let mut first = None;
        for (i, raw) in self.raw.chunks_exact(32).enumerate() {
            let long = raw[0] != 0 && raw[0] != 0xE5 && raw[11] & 0x3F == 0x0F;
            // A piece flagged last starts a name; the slots before it are not its.
            first = match (long, first) {
                (true, _) if raw[0] & 0x40 != 0 => Some(i),
                (true, None) => Some(i),
                (_, f) => f,
            };
            match step(&mut p, raw, wide) {
                Step::End => return None,
                Step::Entry(e) if same(&e.name, name) => return Some((e, i, first.unwrap_or(i))),
                Step::Entry(_) => first = None,
                Step::Skip if !long => first = None,
                Step::Skip => {}
            }
        }
        None
    }

    /// Whether a live short entry already carries `short`.
    pub fn has_short(&self, short: &[u8; 11]) -> bool {
        self.raw
            .chunks_exact(32)
            .take_while(|e| e[0] != 0)
            .any(|e| e[0] != 0xE5 && e[11] & 0x3F != 0x0F && &e[..11] == short)
    }

    /// The first of `k` free slots in a row, free being deleted or past the end.
    pub fn free_run(&self, k: usize) -> Option<usize> {
        let free = |i: usize| matches!(self.raw[i * 32], 0 | 0xE5);
        let n = self.at.len();
        (0..n.saturating_sub(k - 1)).find(|&i| (i..i + k).all(free))
    }
}

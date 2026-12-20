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
//! and the set that names it in its parent (its home), whose length must
//! follow when the directory grows. The root has no home.

use alloc::vec;
use alloc::vec::Vec;

use super::super::chain::clusters;
use super::super::entry::{set, Entry};
use super::super::upcase::Upcase;
use super::super::volume::ExFat;
use crate::{FsError, Sectors};

const MOST: u64 = 256 << 20;

pub(super) struct Home {
    pub raw: Vec<u8>,
    pub at: Vec<u64>,
}

pub(super) struct Dir {
    pub raw: Vec<u8>,
    pub at: Vec<u64>,
    pub clusters: Vec<u32>,
    pub contiguous: bool,
    pub home: Option<Home>,
}

pub(super) fn open<S: Sectors>(
    v: &mut ExFat<S>,
    e: &Entry,
    home: Option<Home>,
) -> Result<Dir, FsError> {
    let cl = v.geo.cluster_bytes as u64;
    let run = match e.first {
        0 => clusters(v, v.geo.root, (MOST / cl) as usize, false, false)?,
        f if e.size <= MOST && e.size.is_multiple_of(cl) => {
            clusters(v, f, (e.size / cl) as usize, e.contiguous, true)?
        }
        _ => return Err(FsError::Corrupt("directory length")),
    };
    let mut raw = vec![0u8; run.len() * cl as usize];
    let mut at = Vec::with_capacity(raw.len() / 32);
    for (i, &c) in run.iter().enumerate() {
        let base = v.cluster_offset(c);
        v.bytes(base, &mut raw[i * cl as usize..(i + 1) * cl as usize])?;
        at.extend((0..cl / 32).map(|k| base + 32 * k));
    }
    Ok(Dir { raw, at, clusters: run, contiguous: e.contiguous && e.first != 0, home })
}

impl Dir {
    /// The set named `name`: its entry, first slot and slot count.
    pub fn find(&self, name: &str, up: &Upcase) -> Option<(Entry, usize, usize)> {
        let n = self.at.len();
        let mut i = 0;
        while i < n {
            let kind = self.raw[i * 32];
            if kind == 0 {
                return None;
            }
            let count = 1 + self.raw[i * 32 + 1] as usize;
            if kind == 0x85 && (3..=19).contains(&count) && i + count <= n {
                if let Some(e) =
                    set(&self.raw[i * 32..(i + count) * 32]).filter(|e| up.same(&e.name, name))
                {
                    return Some((e, i, count));
                }
                i += count;
                continue;
            }
            i += 1;
        }
        None
    }

    /// The home of the set at slot `i`, `count` slots long.
    pub fn home_of(&self, i: usize, count: usize) -> Home {
        Home {
            raw: self.raw[i * 32..(i + count) * 32].to_vec(),
            at: self.at[i..i + count].to_vec(),
        }
    }

    /// The first of `k` free slots in a row: never used, or used and removed.
    /// A set that fits in one sector (16 slots) is only placed inside one,
    /// so its one write cannot be cut in half.
    pub fn free_run(&self, k: usize) -> Option<usize> {
        let free = |i: usize| self.raw[i * 32] & 0x80 == 0;
        let whole = |i: usize| k > 16 || self.at[i] / 512 == self.at[i + k - 1] / 512;
        (0..self.at.len().saturating_sub(k - 1)).find(|&i| whole(i) && (i..i + k).all(free))
    }
}

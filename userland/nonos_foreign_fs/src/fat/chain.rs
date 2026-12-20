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

//! Cluster chains, and file bytes read along one. A chain is followed only
//! as far as its caller can use, so a loop ends at a bound, not a hang.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::dirent::Entry;
use super::table::{link, Link};
use super::volume::Fat;
use crate::{FsError, Sectors};

/// The first `most` clusters of the chain at `first`, and whether it ended
/// within them. A caller asks only for what it can use (a file its size, a
/// directory its limit), so a loop on a damaged drive costs no more reads
/// than a whole file would; a cluster met twice is the loop, refused,
/// since read on it would hand out the same bytes again as if they were new.
pub(super) fn chain<S: Sectors>(
    fat: &mut Fat<S>,
    first: u32,
    most: usize,
) -> Result<(Vec<u32>, bool), FsError> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut at = first;
    while out.len() < most {
        if !seen.insert(at) {
            return Err(FsError::Corrupt("chain loops"));
        }
        out.push(at);
        match link(fat, at)? {
            Link::Next(n) => at = n,
            Link::End => return Ok((out, true)),
            Link::Free => return Err(FsError::Corrupt("chain runs into a free cluster")),
            Link::Bad => return Err(FsError::Corrupt("chain runs into a bad cluster")),
        }
    }
    Ok((out, false))
}

/// Bytes of a file from `offset`, never past its size. The chain must hold
/// every byte the size claims, or the file is corrupt, not short.
pub(super) fn read_file<S: Sectors>(
    fat: &mut Fat<S>,
    e: &Entry,
    offset: u64,
    out: &mut [u8],
) -> Result<usize, FsError> {
    let size = e.size as u64;
    if offset >= size || out.is_empty() {
        return Ok(0);
    }
    if e.first == 0 {
        return Err(FsError::Corrupt("file with bytes and no cluster"));
    }
    let cl = fat.geo.cluster_bytes as u64;
    let (clusters, _) = chain(fat, e.first, size.div_ceil(cl) as usize)?;
    if (clusters.len() as u64) * cl < size {
        return Err(FsError::Corrupt("chain shorter than its file"));
    }
    let want = (size - offset).min(out.len() as u64) as usize;
    let mut done = 0;
    while done < want {
        let at = offset + done as u64;
        let within = at % cl;
        let n = ((cl - within) as usize).min(want - done);
        let start = fat.cluster_offset(clusters[(at / cl) as usize]) + within;
        fat.bytes(start, &mut out[done..done + n])?;
        done += n;
    }
    Ok(want)
}

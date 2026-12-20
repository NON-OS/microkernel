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

//! A directory read whole: the fixed root of FAT12 and FAT16, or a cluster
//! chain. A FAT directory holds at most 65,536 entries, so one longer is
//! corrupt and its reading stops there.

use alloc::vec;
use alloc::vec::Vec;

use super::boot::{Root, Width};
use super::chain::chain;
use super::dirent::{step, Entry, Pieces, Step};
use super::volume::Fat;
use crate::{FsError, Sectors};

const MOST: u64 = 65_536 * 32;

/// The raw bytes of the directory at `first`; 0 is the root.
fn raw<S: Sectors>(fat: &mut Fat<S>, first: u32) -> Result<Vec<u8>, FsError> {
    let start = match (first, fat.geo.root) {
        (0, Root::Fixed { offset, entries }) => {
            let mut out = vec![0u8; entries as usize * 32];
            fat.bytes(offset, &mut out)?;
            return Ok(out);
        }
        (0, Root::Chain(c)) => c,
        (c, _) => c,
    };
    let cl = fat.geo.cluster_bytes as usize;
    let (clusters, ended) = chain(fat, start, (MOST as usize).div_ceil(cl))?;
    if !ended {
        return Err(FsError::Corrupt("directory past 65536 entries"));
    }
    let mut out = vec![0u8; clusters.len() * cl];
    for (i, c) in clusters.iter().enumerate() {
        let at = fat.cluster_offset(*c);
        fat.bytes(at, &mut out[i * cl..(i + 1) * cl])?;
    }
    Ok(out)
}

pub(super) fn entries<S: Sectors>(fat: &mut Fat<S>, first: u32) -> Result<Vec<Entry>, FsError> {
    let wide = fat.geo.width == Width::Fat32;
    let bytes = raw(fat, first)?;
    let mut pieces = Pieces::default();
    let mut out = Vec::new();
    for e in bytes.chunks_exact(32) {
        match step(&mut pieces, e, wide) {
            Step::End => break,
            Step::Skip => {}
            Step::Entry(e) => out.push(e),
        }
    }
    Ok(out)
}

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

//! A directory read whole: the root along its chain, which has no length of
//! its own, or a directory by the length its stream gives. exFAT caps a
//! directory at 256 MiB, so one longer is corrupt.

use alloc::vec;
use alloc::vec::Vec;

use super::chain::clusters;
use super::entry::{entries, Entry};
use super::volume::ExFat;
use crate::{FsError, Sectors};

const MOST: u64 = 256 << 20;

pub(super) fn list<S: Sectors>(v: &mut ExFat<S>, dir: &Entry) -> Result<Vec<Entry>, FsError> {
    let cl = v.geo.cluster_bytes as u64;
    let run = if dir.first == 0 {
        clusters(v, v.geo.root, (MOST / cl) as usize, false, false)?
    } else if dir.size > MOST || !dir.size.is_multiple_of(cl) {
        return Err(FsError::Corrupt("directory length"));
    } else {
        clusters(v, dir.first, (dir.size / cl) as usize, dir.contiguous, true)?
    };
    let mut bytes = vec![0u8; run.len() * cl as usize];
    for (i, c) in run.iter().enumerate() {
        let at = v.cluster_offset(*c);
        v.bytes(at, &mut bytes[i * cl as usize..(i + 1) * cl as usize])?;
    }
    entries(&bytes)
}

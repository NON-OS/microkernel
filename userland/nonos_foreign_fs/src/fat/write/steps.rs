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

//! The steps the writes are made of: a path split into its directory and
//! name, an entry added to a directory (grown by a zeroed cluster when it
//! has no room), an entry pointed at new clusters, a chain freed.

use alloc::vec;

use super::super::boot::Width;
use super::super::chain::chain;
use super::super::dirent::Entry;
use super::super::path::resolve;
use super::super::volume::Fat;
use super::layout::Layout;
use super::names::{alias, long_entries, short_entry, valid};
use super::slots::{Slots, MOST};
use super::table;
use crate::{write_at, FsError, SectorsMut};

/// The directory a path names the parent of, and the last name.
pub(super) fn split<'a, S: SectorsMut>(
    fat: &mut Fat<S>,
    path: &'a str,
) -> Result<(Entry, &'a str), FsError> {
    let path = path.trim_end_matches('/');
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let parent = resolve(fat, dir)?;
    if !parent.dir {
        return Err(FsError::NotDir);
    }
    if !valid(name) {
        return Err(FsError::BadName);
    }
    Ok((parent, name))
}

/// Adds `name` to the directory `s` with its short entry `short`.
pub(super) fn add<S: SectorsMut>(
    fat: &mut Fat<S>,
    lay: &Layout,
    s: &mut Slots,
    name: &str,
    dir: bool,
    first: u32,
    size: u32,
) -> Result<(), FsError> {
    let short = alias(name, |c| s.has_short(c)).ok_or(FsError::Exists)?;
    let mut list = long_entries(name, &short);
    list.push(short_entry(&short, dir, first, size));
    let at = loop {
        match s.free_run(list.len()) {
            Some(i) => break i,
            None => grow(fat, lay, s)?,
        }
    };
    for (k, e) in list.iter().enumerate() {
        write_at(fat.parts().0, s.at[at + k], e)?;
    }
    Ok(())
}

pub(super) fn free_chain<S: SectorsMut>(
    fat: &mut Fat<S>,
    lay: &Layout,
    first: u32,
) -> Result<(), FsError> {
    if first < 2 {
        return Ok(());
    }
    let (clusters, _) = chain(fat, first, fat.geo.clusters as usize)?;
    for c in clusters {
        table::set(fat, lay, c, 0)?;
    }
    Ok(())
}

/// A copy of the short entry `raw` naming `first` and `size`: its names,
/// case and times stay as they were.
pub(super) fn retarget(raw: &[u8], first: u32, size: u32) -> Result<[u8; 32], FsError> {
    let mut e: [u8; 32] = raw.try_into().map_err(|_| FsError::Corrupt("slot"))?;
    e[20..22].copy_from_slice(&((first >> 16) as u16).to_le_bytes());
    e[26..28].copy_from_slice(&(first as u16).to_le_bytes());
    e[28..32].copy_from_slice(&size.to_le_bytes());
    Ok(e)
}

/// One zeroed cluster added to the end of a chained directory.
pub(super) fn grow<S: SectorsMut>(
    fat: &mut Fat<S>,
    lay: &Layout,
    s: &mut Slots,
) -> Result<(), FsError> {
    let Some(clusters) = s.chain.as_mut() else { return Err(FsError::NoSpace) };
    if fat.geo.width == Width::Fat32 && s.at.len() >= MOST {
        return Err(FsError::NoSpace);
    }
    let new = table::free(fat, 1)?[0];
    let cl = fat.geo.cluster_bytes as usize;
    let base = fat.cluster_offset(new);
    write_at(fat.parts().0, base, &vec![0u8; cl])?;
    table::set(fat, lay, new, table::end(fat.geo.width))?;
    let last = *clusters.last().ok_or(FsError::Corrupt("empty directory chain"))?;
    table::set(fat, lay, last, new)?;
    clusters.push(new);
    s.raw.extend(core::iter::repeat_n(0u8, cl));
    s.at.extend((0..cl as u64 / 32).map(|k| base + 32 * k));
    Ok(())
}

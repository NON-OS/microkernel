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
//! name, a set written or added (the directory grown when it has no room),
//! clusters released, and the volume left marked as counted no more.

use alloc::vec::Vec;

use super::super::chain::clusters;
use super::super::entry::Entry;
use super::super::upcase::Upcase;
use super::super::volume::ExFat;
use super::alloc_map::mark;
use super::dir::Dir;
use super::grow::grow;
use super::meta::Meta;
use super::place::{locate, write_slots};
use super::sets::valid;
use crate::{write_at, FsError, SectorsMut};

/// A File entry with its in-use bit clear: a slot free, not the end.
const UNUSED: u8 = 0x05;
/// PercentInUse, which a writer that keeps no count marks unknown.
const PERCENT_IN_USE: u64 = 112;

pub(super) fn split<'a, S: SectorsMut>(
    v: &mut ExFat<S>,
    path: &'a str,
    up: &Upcase,
) -> Result<(Dir, &'a str), FsError> {
    let path = path.trim_end_matches('/');
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    if !valid(name) {
        return Err(FsError::BadName);
    }
    Ok((locate(v, dir, up)?.1, name))
}

pub(super) fn put<S: SectorsMut>(
    v: &mut ExFat<S>,
    d: &Dir,
    at: usize,
    set: &[u8],
) -> Result<(), FsError> {
    write_slots(v, &d.at[at..at + set.len() / 32], set)
}

pub(super) fn add<S: SectorsMut>(
    v: &mut ExFat<S>,
    m: &Meta,
    d: &mut Dir,
    set: &[u8],
) -> Result<(), FsError> {
    let k = set.len() / 32;
    let at = loop {
        match d.free_run(k) {
            Some(i) => break i,
            None => grow(v, m, d)?,
        }
    };
    // A set kept inside one sector can skip slots never used; one of those
    // left before it would end the directory there, so it is marked unused.
    let (mut ats, mut fill) = (Vec::new(), Vec::new());
    for i in 0..at {
        if d.raw[i * 32] != 0 {
            continue;
        }
        d.raw[i * 32] = UNUSED;
        ats.push(d.at[i]);
        fill.extend_from_slice(&d.raw[i * 32..i * 32 + 32]);
    }
    write_slots(v, &ats, &fill)?;
    put(v, d, at, set)
}

pub(super) fn release<S: SectorsMut>(v: &mut ExFat<S>, m: &Meta, e: &Entry) -> Result<(), FsError> {
    if e.first < 2 {
        return Ok(());
    }
    let cl = v.geo.cluster_bytes as u64;
    for c in clusters(v, e.first, e.size.div_ceil(cl) as usize, e.contiguous, true)? {
        mark(v, m, c, false)?;
    }
    Ok(())
}

pub(super) fn finish<S: SectorsMut>(v: &mut ExFat<S>) -> Result<(), FsError> {
    write_at(v.dev_mut(), PERCENT_IN_USE, &[0xFF])?;
    v.dev_mut().flush()
}

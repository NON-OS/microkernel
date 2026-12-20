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

//! Finding the directory a path names, walked from the root with the home
//! of each step kept, and writing a set over the slots it takes.

use super::super::entry::Entry;
use super::super::upcase::Upcase;
use super::super::volume::ExFat;
use super::dir::{open, Dir};
use crate::{write_at, FsError, Sectors, SectorsMut};

/// The entry and directory `path` names, walked from the root.
pub(super) fn locate<S: Sectors>(
    v: &mut ExFat<S>,
    path: &str,
    up: &Upcase,
) -> Result<(Entry, Dir), FsError> {
    let mut entry = super::super::path::root();
    let mut dir = open(v, &entry, None)?;
    for part in path.split('/').filter(|p| !p.is_empty()) {
        let (e, i, count) = dir.find(part, up).ok_or(FsError::NotFound)?;
        if !e.dir {
            return Err(FsError::NotDir);
        }
        let home = dir.home_of(i, count);
        dir = open(v, &e, Some(home))?;
        entry = e;
    }
    Ok((entry, dir))
}

/// Writes a set over the slots at `ats`, each run of slots that lie side by
/// side in one write: a set inside one sector then reaches the disk whole
/// or not at all, since a half-written set fails its checksum and the file
/// would read as gone.
pub(super) fn write_slots<S: SectorsMut>(
    v: &mut ExFat<S>,
    ats: &[u64],
    set: &[u8],
) -> Result<(), FsError> {
    let mut i = 0;
    while i < ats.len() {
        let mut j = i + 1;
        while j < ats.len() && ats[j] == ats[j - 1] + 32 {
            j += 1;
        }
        write_at(v.dev_mut(), ats[i], &set[i * 32..j * 32])?;
        i = j;
    }
    Ok(())
}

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

//! A path looked up from the root, one name at a time, ignoring case.

use alloc::string::String;

use super::dir::entries;
use super::dirent::Entry;
use super::name::same;
use super::volume::Fat;
use crate::{FsError, Sectors};

pub(super) fn resolve<S: Sectors>(fat: &mut Fat<S>, path: &str) -> Result<Entry, FsError> {
    let mut at = Entry { name: String::new(), dir: true, first: 0, size: 0 };
    for part in path.split('/').filter(|p| !p.is_empty()) {
        if !at.dir {
            return Err(FsError::NotDir);
        }
        let found = entries(fat, at.first)?.into_iter().find(|e| same(&e.name, part));
        at = found.ok_or(FsError::NotFound)?;
        if at.dir && at.first < 2 {
            return Err(FsError::Corrupt("directory with no cluster"));
        }
    }
    Ok(at)
}

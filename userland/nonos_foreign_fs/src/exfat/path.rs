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

//! A path looked up from the root, one name at a time, in the case the
//! up-case table of the volume folds names to.

use alloc::string::String;

use super::dir::list;
use super::entry::Entry;
use super::volume::ExFat;
use crate::{FsError, Sectors};

/// The root: a directory with no name, first cluster 0 standing for it.
pub(super) fn root() -> Entry {
    Entry { name: String::new(), dir: true, first: 0, size: 0, valid: 0, contiguous: false }
}

pub(super) fn resolve<S: Sectors>(v: &mut ExFat<S>, path: &str) -> Result<Entry, FsError> {
    let mut at = root();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        if !at.dir {
            return Err(FsError::NotDir);
        }
        let found = list(v, &at)?.into_iter().find(|e| v.same_name(&e.name, part));
        at = found.ok_or(FsError::NotFound)?;
        if at.dir && at.first < 2 {
            return Err(FsError::Corrupt("directory with no cluster"));
        }
    }
    Ok(at)
}

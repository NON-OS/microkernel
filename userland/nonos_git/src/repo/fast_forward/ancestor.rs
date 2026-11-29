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
//! Whether one commit is in another's history.

extern crate alloc;

use alloc::vec::Vec;

use crate::commit::parse as parse_commit;
use crate::object::ObjectKind;
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::storage::Storage;

use super::super::error::RepoError;

/// Whether `ancestor` is `descendant` or reachable from it through parents.
///
/// The walk stops at `shallow` commits, whose parents are not here; an
/// ancestor below the cut reads as not found, which refuses a fast-forward
/// that cannot be shown safe rather than allowing one that cannot be checked.
pub fn is_ancestor<S: Storage>(
    storage: &S,
    git_dir: &str,
    ancestor: &ObjectId,
    descendant: &ObjectId,
    shallow: &[ObjectId],
) -> Result<bool, RepoError> {
    let mut stack = Vec::from([*descendant]);
    let mut seen: Vec<ObjectId> = Vec::new();
    while let Some(id) = stack.pop() {
        if id == *ancestor {
            return Ok(true);
        }
        let Err(at) = seen.binary_search(&id) else {
            continue;
        };
        seen.insert(at, id);
        if shallow.contains(&id) {
            continue;
        }
        let (kind, body) = read_object(storage, git_dir, &id)?;
        if kind != ObjectKind::Commit {
            return Err(RepoError::WrongKind);
        }
        stack.extend(parse_commit(&body)?.parents);
    }
    Ok(false)
}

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
//! Checking that a fetch left every new commit whole.

extern crate alloc;

use alloc::vec::Vec;

use crate::commit::parse as parse_commit;
use crate::object::ObjectKind;
use crate::odb::{contains_object, read_object, OdbError};
use crate::oid::ObjectId;
use crate::storage::Storage;

use super::super::error::RepoError;

/// Walk the commits from `tip` back to where the history was already here
/// (`known`) or is cut (`shallow`), and check each commit reads as one and
/// its root tree is present.
///
/// Returns the number of commits walked. A missing commit or root tree is
/// `Odb(NotFound)`; an object named as a commit that is not one is
/// `WrongKind`. A tree is checked for presence only, not walked: a full walk of
/// every tree and blob is git's `--check-connectivity`, which this does not
/// yet do, and the caller states that.
pub fn check_commits<S: Storage>(
    storage: &S,
    git_dir: &str,
    tip: &ObjectId,
    known: &[ObjectId],
    shallow: &[ObjectId],
) -> Result<usize, RepoError> {
    let mut stack: Vec<ObjectId> = Vec::from([*tip]);
    let mut seen: Vec<ObjectId> = Vec::new();
    while let Some(id) = stack.pop() {
        if known.contains(&id) || seen.binary_search(&id).is_ok() {
            continue;
        }
        let (kind, body) = read_object(storage, git_dir, &id)?;
        if kind != ObjectKind::Commit {
            return Err(RepoError::WrongKind);
        }
        let commit = parse_commit(&body)?;
        if !contains_object(storage, git_dir, &commit.tree) {
            return Err(RepoError::Odb(OdbError::NotFound));
        }
        if let Err(at) = seen.binary_search(&id) {
            seen.insert(at, id);
        }
        if !shallow.contains(&id) {
            stack.extend(commit.parents.iter().copied());
        }
    }
    Ok(seen.len())
}

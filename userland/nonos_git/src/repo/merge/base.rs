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
//! The best common ancestors of two commits.

extern crate alloc;

use alloc::vec::Vec;

use crate::commit::parse as parse_commit;
use crate::object::ObjectKind;
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::storage::Storage;

use super::super::error::RepoError;
use super::super::fast_forward::is_ancestor;
use super::super::fetch::read_shallow;

fn parents<S: Storage>(
    storage: &S,
    git_dir: &str,
    id: &ObjectId,
) -> Result<Vec<ObjectId>, RepoError> {
    let (kind, body) = read_object(storage, git_dir, id)?;
    if kind != ObjectKind::Commit {
        return Err(RepoError::WrongKind);
    }
    Ok(parse_commit(&body)?.parents)
}

/// Every commit reachable from `from`, itself included, sorted; the walk
/// stops at the shallow edge, whose parents are not here.
fn ancestors<S: Storage>(
    storage: &S,
    git_dir: &str,
    from: &ObjectId,
    shallow: &[ObjectId],
) -> Result<Vec<ObjectId>, RepoError> {
    let mut seen: Vec<ObjectId> = Vec::new();
    let mut stack = Vec::from([*from]);
    while let Some(id) = stack.pop() {
        let Err(at) = seen.binary_search(&id) else { continue };
        seen.insert(at, id);
        if !shallow.contains(&id) {
            stack.extend(parents(storage, git_dir, &id)?);
        }
    }
    Ok(seen)
}

/// The best common ancestors of `a` and `b`: commits both reach, none of
/// which another of them reaches (`git merge-base --all`). Walking back from
/// `b`, a commit `a` reaches is a candidate and the walk does not go past it;
/// then any candidate that is an ancestor of another is dropped.
pub fn merge_bases<S: Storage>(
    storage: &S,
    git_dir: &str,
    a: &ObjectId,
    b: &ObjectId,
) -> Result<Vec<ObjectId>, RepoError> {
    let shallow = read_shallow(storage, git_dir)?;
    let from_a = ancestors(storage, git_dir, a, &shallow)?;
    let mut candidates: Vec<ObjectId> = Vec::new();
    let mut seen: Vec<ObjectId> = Vec::new();
    let mut stack = Vec::from([*b]);
    while let Some(id) = stack.pop() {
        let Err(at) = seen.binary_search(&id) else { continue };
        seen.insert(at, id);
        if from_a.binary_search(&id).is_ok() {
            candidates.push(id);
            continue;
        }
        if !shallow.contains(&id) {
            stack.extend(parents(storage, git_dir, &id)?);
        }
    }
    let mut best = Vec::new();
    for c in &candidates {
        let mut dominated = false;
        for d in &candidates {
            if c != d && is_ancestor(storage, git_dir, c, d, &shallow)? {
                dominated = true;
                break;
            }
        }
        if !dominated {
            best.push(*c);
        }
    }
    best.sort();
    best.dedup();
    Ok(best)
}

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
//! The commits a push has to carry, and where they meet what the receiver
//! has.

extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::object::ObjectKind;
use crate::odb::{contains_object, read_object};
use crate::oid::ObjectId;
use crate::storage::Storage;

use super::super::error::RepoError;
use super::super::fetch::read_shallow;

/// What a push carries: the commits the receiver lacks, in the order found
/// from `head`, and the edge, the commits it has that a carried commit names
/// as a parent. Everything under an edge commit's tree is the receiver's too.
pub(super) struct Range {
    pub carry: Vec<ObjectId>,
    pub edges: Vec<ObjectId>,
}

/// The commits reachable from `head` and not from any id in `have` (the
/// receiver's advertised tips). A tip not held here says nothing about what
/// it has below it and is passed over; the walks stop at shallow commits,
/// whose parents are not here.
///
/// A tip is a commit the receiver has with all its history, so every
/// ancestor of a tip held here is taken as the receiver's. Stopping only at
/// the tips themselves, as this used to, carried a branch forked from an
/// older commit all the way down to the root.
pub(super) fn commits<S: Storage>(
    storage: &S,
    git_dir: &str,
    head: &ObjectId,
    have: &[ObjectId],
) -> Result<Range, RepoError> {
    let shallow = read_shallow(storage, git_dir)?;
    let mut theirs = BTreeSet::new();
    let mut queue: Vec<ObjectId> =
        have.iter().filter(|id| contains_object(storage, git_dir, id)).copied().collect();
    while let Some(id) = queue.pop() {
        if !theirs.insert(id) {
            continue;
        }
        let (kind, content) = read_object(storage, git_dir, &id)?;
        // An annotated tag's object is the receiver's; what it points at is
        // reached from the tip the tag peels to, which is advertised too.
        if kind != ObjectKind::Commit || shallow.contains(&id) {
            continue;
        }
        for parent in crate::commit::parse(&content)?.parents {
            if contains_object(storage, git_dir, &parent) {
                queue.push(parent);
            }
        }
    }

    let mut carry = Vec::new();
    let mut edges = BTreeSet::new();
    let mut seen = BTreeSet::new();
    queue.push(*head);
    while let Some(id) = queue.pop() {
        if theirs.contains(&id) {
            edges.insert(id);
            continue;
        }
        if !seen.insert(id) {
            continue;
        }
        let (kind, content) = read_object(storage, git_dir, &id)?;
        if kind != ObjectKind::Commit {
            return Err(RepoError::WrongKind);
        }
        let commit = crate::commit::parse(&content)?;
        carry.push(id);
        if !shallow.contains(&id) {
            queue.extend_from_slice(&commit.parents);
        }
    }
    Ok(Range { carry, edges: edges.into_iter().collect() })
}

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
//! The object list a push sends.

extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::object::ObjectKind;
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::storage::Storage;

use super::super::error::RepoError;
use super::history::commits;
use super::tree_walk::{collect, mark, Outgoing};

/// Every object the receiver needs to hold `head`, given the ids in `have`
/// that it already has (its advertised tips).
///
/// Only what the receiver lacks: the commits not in the history of a tip
/// held here, and of their trees and blobs only those not under the tree
/// of an edge commit (one the receiver has that a sent commit names as a
/// parent). Commits come before the trees and blobs they name. Nothing in
/// the format requires that order, but it keeps a pack readable in one
/// forward pass.
pub fn objects_to_send<S: Storage>(
    storage: &S,
    git_dir: &str,
    head: &ObjectId,
    have: &[ObjectId],
) -> Result<Vec<(ObjectKind, Vec<u8>)>, RepoError> {
    Ok(outgoing(storage, git_dir, head, have)?.into_iter().map(|o| (o.kind, o.content)).collect())
}

pub(super) fn outgoing<S: Storage>(
    storage: &S,
    git_dir: &str,
    head: &ObjectId,
    have: &[ObjectId],
) -> Result<Vec<Outgoing>, RepoError> {
    let range = commits(storage, git_dir, head, have)?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for edge in &range.edges {
        mark(storage, git_dir, &tree_of(storage, git_dir, edge)?, &mut seen)?;
    }
    for id in &range.carry {
        let (_kind, content) = read_object(storage, git_dir, id)?;
        let commit = crate::commit::parse(&content)?;
        let old = match commit.parents.first() {
            Some(parent) if crate::odb::contains_object(storage, git_dir, parent) => {
                Some(tree_of(storage, git_dir, parent)?)
            }
            _ => None,
        };
        let tree = commit.tree;
        out.push(Outgoing { id: *id, kind: ObjectKind::Commit, content, base: None });
        collect(storage, git_dir, &tree, old, &mut seen, &mut out)?;
    }
    Ok(out)
}

fn tree_of<S: Storage>(
    storage: &S,
    git_dir: &str,
    commit: &ObjectId,
) -> Result<ObjectId, RepoError> {
    let (kind, content) = read_object(storage, git_dir, commit)?;
    if kind != ObjectKind::Commit {
        return Err(RepoError::WrongKind);
    }
    Ok(crate::commit::parse(&content)?.tree)
}

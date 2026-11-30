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

//! Recording a commit.

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;

use crate::commit::{encode, Commit};
use crate::object::ObjectKind;
use crate::odb::write_object;
use crate::oid::ObjectId;
use crate::refs::{read_head, resolve_head, update_ref, Head};
use crate::storage::Storage;

use super::error::RepoError;
use super::request::CommitRequest;

/// Write a commit and move the current branch to it.
///
/// The object is written before the ref moves: a failure then leaves an
/// unreferenced object, which is harmless, where the other order would leave a
/// branch naming an object that is not there.
pub fn commit<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    request: &CommitRequest,
) -> Result<ObjectId, RepoError> {
    let head = read_head(storage, git_dir).ok_or(RepoError::NoHead)?;

    let mut parents = Vec::new();
    if let Some(parent) = resolve_head(storage, git_dir) {
        parents.push(parent);
    }
    // A merge that stopped for conflicts left the other side here; the
    // commit that concludes it records that side as its second parent.
    let merge_head = super::merge::read_merge_head(storage, git_dir)?;
    if let Some(other) = merge_head {
        parents.push(other);
    }

    let object = Commit {
        tree: request.tree,
        parents,
        author: request.author.clone(),
        committer: request.committer.clone(),
        message: request.message.clone(),
    };
    let id = write_object(storage, git_dir, ObjectKind::Commit, &encode(&object))?;

    match head {
        Head::Branch(branch) => update_ref(storage, git_dir, &branch, &id)?,
        // Detached: git moves HEAD itself rather than any branch.
        Head::Detached(_) => {
            let line = format!("{}\n", id.to_hex());
            storage.write(&format!("{git_dir}/HEAD"), line.as_bytes())?;
        }
    }
    if merge_head.is_some() {
        super::merge::clear_merge_state(storage, git_dir)?;
    }
    Ok(id)
}

/// Whether a commit of `tree` would record nothing new, so that `git
/// commit` refuses it ("nothing to commit"): the tree is the one HEAD's
/// commit already has, or with no commit yet, the empty tree. A merge in
/// progress always has something to record, its second parent, even when
/// the merged tree equals HEAD's.
pub fn nothing_to_commit<S: Storage>(
    storage: &S,
    git_dir: &str,
    tree: &ObjectId,
) -> Result<bool, RepoError> {
    if super::merge::read_merge_head(storage, git_dir)?.is_some() {
        return Ok(false);
    }
    match resolve_head(storage, git_dir) {
        Some(head) => {
            let (kind, body) = crate::odb::read_object(storage, git_dir, &head)?;
            if kind != ObjectKind::Commit {
                return Err(RepoError::WrongKind);
            }
            Ok(crate::commit::parse(&body)?.tree == *tree)
        }
        None => Ok(*tree == crate::object::frame(ObjectKind::Tree, b"").1),
    }
}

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
//! Moving a branch forward to a commit that contains it.

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;

use crate::commit::parse as parse_commit;
use crate::index::IndexEntry;
use crate::object::{frame, ObjectKind};
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::refs::{read_head, resolve_head, update_ref, Head};
use crate::storage::{Storage, StorageError};
use crate::tree::Mode;

use super::super::error::RepoError;
use super::super::fetch::read_shallow;
use super::super::read_index::read_index;
use super::super::write_index::write_index;
use super::ancestor::is_ancestor;
use super::flatten::flatten;

/// What a fast-forward did.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Forwarded {
    /// Where the branch was.
    pub from: ObjectId,
    /// Where it is now.
    pub to: ObjectId,
    /// Paths written to the work tree.
    pub written: usize,
    /// Paths removed from the work tree.
    pub removed: usize,
}

/// Move the current branch to `target` when the branch is in its history,
/// updating the work tree under `prefix` and the index to match.
///
/// Nothing is written until every check passes: the index must be exactly
/// the branch's tree (nothing staged), and every path that changes must be
/// in the work tree as the branch has it (nothing unstaged in the way, and
/// no untracked file where a new one goes). Only the changed paths are
/// touched. The index is written after the files and the ref last, so an
/// interrupted update leaves the branch where it was. A directory left empty
/// by a removal stays: `Storage` has no way to remove one yet. For the same
/// reason a directory that becomes a file is refused as `LocalChanges`,
/// because the directory is still there where the file must go.
pub fn fast_forward<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    target: &ObjectId,
) -> Result<Forwarded, RepoError> {
    let branch = match read_head(storage, git_dir).ok_or(RepoError::NoHead)? {
        Head::Branch(name) => name,
        Head::Detached(_) => return Err(RepoError::Detached),
    };
    let from = resolve_head(storage, git_dir).ok_or(RepoError::NoHead)?;
    if from == *target {
        return Ok(Forwarded { from, to: from, written: 0, removed: 0 });
    }
    let shallow = read_shallow(storage, git_dir)?;
    if !is_ancestor(storage, git_dir, &from, target, &shallow)? {
        return Err(RepoError::NotFastForward);
    }
    let (written, removed) = switch_tree(storage, git_dir, prefix, &from, target)?;
    update_ref(storage, git_dir, &branch, target)?;
    Ok(Forwarded { from, to: *target, written, removed })
}

/// Put the work tree under `prefix` and the index from commit `from`'s tree
/// to commit `to`'s, with the checks `fast_forward` makes: the index must
/// be exactly `from`'s tree, every path that changes must hold what `from`
/// has there, and no untracked file may stand where a new one goes.
/// Nothing is written until every check passes; no ref is moved. Answers
/// how many paths were written and removed.
pub(in crate::repo) fn switch_tree<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    from: &ObjectId,
    to: &ObjectId,
) -> Result<(usize, usize), RepoError> {
    let old = flatten(storage, git_dir, &tree_of(storage, git_dir, from)?)?;
    let new = flatten(storage, git_dir, &tree_of(storage, git_dir, to)?)?;
    let staged = read_index(storage, git_dir)?;
    if !same_paths(&staged, &old) {
        return Err(RepoError::LocalChanges);
    }
    let plan = changes(&old, &new);
    for step in &plan {
        match step {
            Step::Keep(_) => {}
            Step::Write { now, was: Some(was) } => {
                unchanged(storage, &format!("{prefix}{}", now.path), was)?
            }
            Step::Write { now, was: None } => {
                if now.mode != Mode::Submodule && storage.exists(&format!("{prefix}{}", now.path)) {
                    return Err(RepoError::LocalChanges);
                }
            }
            Step::Remove(was) => unchanged(storage, &format!("{prefix}{}", was.path), was)?,
        }
    }
    // Removals first, so a file that becomes a directory is out of the way
    // before anything is written under its name.
    let mut removed = 0usize;
    for step in &plan {
        if let Step::Remove(was) = step {
            if was.mode == Mode::Submodule {
                // Its directory may hold the submodule's checkout; git leaves it.
                removed += 1;
                continue;
            }
            match storage.remove_file(&format!("{prefix}{}", was.path)) {
                Ok(()) | Err(StorageError::NotFound) => {}
                Err(e) => return Err(e.into()),
            }
            removed += 1;
        }
    }
    let mut index: Vec<IndexEntry> = Vec::with_capacity(new.len());
    let mut written = 0usize;
    for step in plan {
        match step {
            // The staged entry already carries the size git recorded.
            Step::Keep(at) => index.push(staged[at].clone()),
            Step::Write { now, .. } if now.mode == Mode::Submodule => {
                storage.create_dir_all(&format!("{prefix}{}", now.path))?;
                index.push(now);
                written += 1;
            }
            Step::Write { now, .. } => {
                let (kind, content) = read_object(storage, git_dir, &now.id)?;
                if kind != ObjectKind::Blob {
                    return Err(RepoError::WrongKind);
                }
                let path = format!("{prefix}{}", now.path);
                storage.write(&path, &content)?;
                storage.set_executable(&path, now.mode == Mode::Executable)?;
                let size = content.len().min(u32::MAX as usize) as u32;
                index.push(IndexEntry { size, ..now });
                written += 1;
            }
            Step::Remove(_) => {}
        }
    }
    write_index(storage, git_dir, &index)?;
    Ok((written, removed))
}

fn tree_of<S: Storage>(
    storage: &S,
    git_dir: &str,
    commit: &ObjectId,
) -> Result<ObjectId, RepoError> {
    let (kind, body) = read_object(storage, git_dir, commit)?;
    if kind != ObjectKind::Commit {
        return Err(RepoError::WrongKind);
    }
    Ok(parse_commit(&body)?.tree)
}

/// The index and a tree agree when they list the same paths with the same
/// ids and modes; sizes are a cache and not compared.
fn same_paths(index: &[IndexEntry], tree: &[IndexEntry]) -> bool {
    index.len() == tree.len()
        && index.iter().zip(tree).all(|(a, b)| a.path == b.path && a.id == b.id && a.mode == b.mode)
}

/// One path's part in the update.
enum Step {
    /// Unchanged: the staged entry at this place in the index stays.
    Keep(usize),
    /// New or changed: write `now`, which replaces `was` if there was one.
    Write { now: IndexEntry, was: Option<IndexEntry> },
    /// In the old tree only.
    Remove(IndexEntry),
}

/// Walk both sorted lists once, in index order, so the plan costs one pass
/// over the two trees whatever their size. `Keep` carries the position in
/// `old`, which `same_paths` has shown to be the index's too.
fn changes(old: &[IndexEntry], new: &[IndexEntry]) -> Vec<Step> {
    let mut out = Vec::with_capacity(new.len());
    let (mut i, mut j) = (0usize, 0usize);
    while i < old.len() || j < new.len() {
        let order = match (old.get(i), new.get(j)) {
            (Some(o), Some(n)) => o.path.as_bytes().cmp(n.path.as_bytes()),
            (Some(_), None) => core::cmp::Ordering::Less,
            _ => core::cmp::Ordering::Greater,
        };
        match order {
            core::cmp::Ordering::Less => {
                out.push(Step::Remove(old[i].clone()));
                i += 1;
            }
            core::cmp::Ordering::Greater => {
                out.push(Step::Write { now: new[j].clone(), was: None });
                j += 1;
            }
            core::cmp::Ordering::Equal => {
                if old[i].id == new[j].id && old[i].mode == new[j].mode {
                    out.push(Step::Keep(i));
                } else {
                    out.push(Step::Write { now: new[j].clone(), was: Some(old[i].clone()) });
                }
                i += 1;
                j += 1;
            }
        }
    }
    out
}

/// The work tree file at `path` still holds what `was` records. A
/// submodule's directory belongs to that submodule's own repository and is
/// not compared here.
fn unchanged<S: Storage>(storage: &S, path: &str, was: &IndexEntry) -> Result<(), RepoError> {
    if was.mode == Mode::Submodule {
        return Ok(());
    }
    let content = match storage.read(path) {
        Ok(c) => c,
        // Already gone is a change only the person made, and it is in the way.
        Err(_) => return Err(RepoError::LocalChanges),
    };
    let (_, id) = frame(ObjectKind::Blob, &content);
    match id == was.id {
        true => Ok(()),
        false => Err(RepoError::LocalChanges),
    }
}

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
//! `git merge <commit>`: bringing another line of history into this branch.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::commit::{encode, parse as parse_commit, Commit, Signature};
use crate::index::IndexEntry;
use crate::object::{frame, ObjectKind};
use crate::odb::{read_object, write_object};
use crate::oid::ObjectId;
use crate::refs::{read_head, resolve_head, update_ref, Head};
use crate::storage::{Storage, StorageError};
use crate::tree::Mode;

use super::error::RepoError;
use super::fast_forward::{fast_forward, flatten, Forwarded};
use super::read_index::read_index;
use super::tree_build::write_tree;
use super::write_index::write_index;

mod abort;
mod base;
mod state;
mod tree;

pub use abort::abort_merge;
pub(in crate::repo) use abort::reset_to;
pub use base::merge_bases;
pub use state::{clear_merge_state, read_merge_head, write_merge_state};
pub use tree::{merge_trees, Resolved, TreeMerge};

/// How a merge ended.
#[derive(Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    /// The other side is already in this branch's history.
    AlreadyUpToDate,
    /// This branch was in the other's history and moved to it.
    FastForward(Forwarded),
    /// A merge commit was made.
    Merged { commit: ObjectId, messages: Vec<String> },
    /// Conflicts were left in the index and the work tree for the person;
    /// `MERGE_HEAD` records the other side for the commit that finishes it.
    Conflicted { conflicts: usize, messages: Vec<String> },
}

/// Merge `theirs`, named `name` as the person named it, into the current
/// branch and the work tree under `prefix`.
///
/// Refused, with nothing changed: while a merge is in progress; when anything
/// is staged; when the two share no history or have more than one best
/// common ancestor; when a path would be a file on one side and a directory
/// on the other; and when a path the merge writes holds unstaged changes or
/// an untracked file. Renames are not detected: a renamed file merges as a
/// removal and an addition.
///
/// `who` signs the merge commit. Up to date and fast-forward need no one, as
/// in git; a merge that would record a commit, clean or conflicted, is
/// refused as `NoIdentity` without it, before anything is written.
pub fn merge<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    theirs: &ObjectId,
    name: &str,
    who: Option<&Signature>,
) -> Result<MergeOutcome, RepoError> {
    if read_merge_head(storage, git_dir)?.is_some() {
        return Err(RepoError::MergeInProgress);
    }
    let branch = match read_head(storage, git_dir).ok_or(RepoError::NoHead)? {
        Head::Branch(b) => b,
        Head::Detached(_) => return Err(RepoError::Detached),
    };
    let ours = resolve_head(storage, git_dir).ok_or(RepoError::NoHead)?;
    let head_flat = flatten(storage, git_dir, &tree_of(storage, git_dir, &ours)?)?;
    let staged = read_index(storage, git_dir)?;
    let same = staged.len() == head_flat.len()
        && staged
            .iter()
            .zip(&head_flat)
            .all(|(a, b)| a.path == b.path && a.id == b.id && a.mode == b.mode && a.stage == 0);
    if !same {
        return Err(RepoError::LocalChanges);
    }
    let bases = merge_bases(storage, git_dir, &ours, theirs)?;
    if bases.contains(theirs) {
        return Ok(MergeOutcome::AlreadyUpToDate);
    }
    if bases.contains(&ours) {
        return Ok(MergeOutcome::FastForward(fast_forward(storage, git_dir, prefix, theirs)?));
    }
    let base = match bases.as_slice() {
        [] => return Err(RepoError::Unrelated),
        [one] => *one,
        _ => return Err(RepoError::CrissCross),
    };
    let who = who.ok_or(RepoError::NoIdentity)?;
    let base_flat = flatten(storage, git_dir, &tree_of(storage, git_dir, &base)?)?;
    let theirs_flat = flatten(storage, git_dir, &tree_of(storage, git_dir, theirs)?)?;
    let merged = merge_trees(storage, git_dir, &base_flat, &head_flat, &theirs_flat, "HEAD", name)?;
    check_paths(&merged)?;
    let plan = plan(storage, git_dir, prefix, &merged, &head_flat)?;
    apply(storage, prefix, &plan)?;
    let index = index_of(storage, git_dir, &merged, &staged)?;
    write_index(storage, git_dir, &index)?;
    let message = message(storage, git_dir, name, &branch);
    if merged.conflicts > 0 {
        let mut msg = message.clone();
        msg.push_str("\n# Conflicts:\n");
        for (path, r) in &merged.paths {
            if matches!(r, Resolved::Conflict { .. }) {
                msg.push_str(&format!("#\t{path}\n"));
            }
        }
        write_merge_state(storage, git_dir, theirs, &msg)?;
        return Ok(MergeOutcome::Conflicted {
            conflicts: merged.conflicts,
            messages: merged.messages,
        });
    }
    let tree = write_tree(storage, git_dir, &index)?;
    let commit = Commit {
        tree,
        parents: Vec::from([ours, *theirs]),
        author: who.clone(),
        committer: who.clone(),
        message,
    };
    let id = write_object(storage, git_dir, ObjectKind::Commit, &encode(&commit))?;
    update_ref(storage, git_dir, &branch, &id)?;
    Ok(MergeOutcome::Merged { commit: id, messages: merged.messages })
}

/// git's merge message: what was merged, and `into <branch>` unless the
/// branch is `main` or `master` (fmt-merge-msg's default `merge.suppressDest`).
fn message<S: Storage>(storage: &S, git_dir: &str, name: &str, branch: &str) -> String {
    let has = |full: &str| {
        storage.exists(&format!("{git_dir}/{full}"))
            || storage.read(&format!("{git_dir}/packed-refs")).is_ok_and(|p| {
                p.split(|b| *b == b'\n').any(|l| l.len() > 41 && &l[41..] == full.as_bytes())
            })
    };
    let what = if has(&format!("refs/heads/{name}")) {
        format!("branch '{name}'")
    } else if has(&format!("refs/remotes/{name}")) {
        format!("remote-tracking branch '{name}'")
    } else if has(&format!("refs/tags/{name}")) {
        format!("tag '{name}'")
    } else {
        format!("commit '{name}'")
    };
    if branch == "main" || branch == "master" {
        format!("Merge {what}\n")
    } else {
        format!("Merge {what} into {branch}\n")
    }
}

/// Refuse a result where one path is a file and another sits below it.
pub(in crate::repo) fn check_paths(merged: &TreeMerge) -> Result<(), RepoError> {
    let mut present: Vec<&str> = merged
        .paths
        .iter()
        .filter(|(_, r)| !matches!(r, Resolved::Removed))
        .map(|(p, _)| p.as_str())
        .collect();
    present.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    for (i, p) in present.iter().enumerate() {
        // A path under `p` sorts after it, though not always next to it:
        // "a", "a.txt", "a/b". Look ahead while the prefix can still match.
        for q in &present[i + 1..] {
            if q.len() > p.len() && q.starts_with(p) {
                if q.as_bytes()[p.len()] == b'/' {
                    return Err(RepoError::PathClash);
                }
            } else if !q.starts_with(p) {
                break;
            }
        }
    }
    Ok(())
}

/// One work tree change the merge makes.
pub(in crate::repo) enum Change {
    Write { path: String, mode: Mode, content: Vec<u8> },
    Remove { path: String },
}

/// The work tree changes, after checking each path they touch holds what
/// `HEAD` has there (or nothing, where `HEAD` has nothing).
pub(in crate::repo) fn plan<S: Storage>(
    storage: &S,
    git_dir: &str,
    prefix: &str,
    merged: &TreeMerge,
    head: &[IndexEntry],
) -> Result<Vec<Change>, RepoError> {
    let mut out = Vec::new();
    for (path, r) in &merged.paths {
        let was = head
            .binary_search_by(|e| e.path.as_bytes().cmp(path.as_bytes()))
            .ok()
            .map(|i| &head[i]);
        let want: Option<(Mode, Vec<u8>)> = match r {
            Resolved::Clean { mode, id } => {
                if was.is_some_and(|w| w.id == *id && w.mode == *mode) {
                    continue;
                }
                if *mode == Mode::Submodule {
                    None
                } else {
                    Some((*mode, blob(storage, git_dir, id)?))
                }
            }
            Resolved::Removed => {
                if was.is_none() {
                    continue;
                }
                None
            }
            Resolved::Conflict { worktree, .. } => worktree.clone(),
        };
        let full = format!("{prefix}{path}");
        match was {
            Some(w) if w.mode == Mode::Submodule => {}
            Some(w) => {
                let now = storage.read(&full).map_err(|_| RepoError::LocalChanges)?;
                if frame(ObjectKind::Blob, &now).1 != w.id {
                    return Err(RepoError::LocalChanges);
                }
            }
            None if want.is_some() && storage.exists(&full) => return Err(RepoError::LocalChanges),
            None => {}
        }
        match want {
            Some((mode, content)) => out.push(Change::Write { path: full, mode, content }),
            None if was.is_some_and(|w| w.mode != Mode::Submodule) => {
                out.push(Change::Remove { path: full })
            }
            None => {}
        }
    }
    Ok(out)
}

pub(in crate::repo) fn apply<S: Storage>(
    storage: &mut S,
    _prefix: &str,
    plan: &[Change],
) -> Result<(), RepoError> {
    for c in plan {
        if let Change::Remove { path } = c {
            match storage.remove_file(path) {
                Ok(()) | Err(StorageError::NotFound) => {}
                Err(e) => return Err(e.into()),
            }
        }
    }
    for c in plan {
        if let Change::Write { path, mode, content } = c {
            storage.write(path, content)?;
            storage.set_executable(path, *mode == Mode::Executable)?;
        }
    }
    Ok(())
}

/// The index after the merge: one entry per clean path, stages 1 to 3 for
/// each conflict. Sizes are kept from the staged entry where the path did
/// not change, and otherwise taken from the blob.
pub(in crate::repo) fn index_of<S: Storage>(
    storage: &S,
    git_dir: &str,
    merged: &TreeMerge,
    staged: &[IndexEntry],
) -> Result<Vec<IndexEntry>, RepoError> {
    let mut out = Vec::with_capacity(merged.paths.len());
    for (path, r) in &merged.paths {
        match r {
            Resolved::Removed => {}
            Resolved::Clean { mode, id } => {
                let size = match staged
                    .binary_search_by(|e| e.path.as_bytes().cmp(path.as_bytes()))
                    .ok()
                    .map(|i| &staged[i])
                {
                    Some(e) if e.id == *id => e.size,
                    _ if *mode == Mode::Submodule => 0,
                    _ => blob(storage, git_dir, id)?.len().min(u32::MAX as usize) as u32,
                };
                out.push(IndexEntry { path: path.clone(), mode: *mode, id: *id, size, stage: 0 });
            }
            Resolved::Conflict { stages, .. } => {
                for (n, s) in stages.iter().enumerate() {
                    if let Some((mode, id)) = s {
                        out.push(IndexEntry {
                            path: path.clone(),
                            mode: *mode,
                            id: *id,
                            size: 0,
                            stage: n as u8 + 1,
                        });
                    }
                }
            }
        }
    }
    Ok(out)
}

pub(in crate::repo) fn tree_of<S: Storage>(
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

pub(in crate::repo) fn blob<S: Storage>(
    storage: &S,
    git_dir: &str,
    id: &ObjectId,
) -> Result<Vec<u8>, RepoError> {
    let (kind, content) = read_object(storage, git_dir, id)?;
    match kind {
        ObjectKind::Blob => Ok(content),
        _ => Err(RepoError::WrongKind),
    }
}

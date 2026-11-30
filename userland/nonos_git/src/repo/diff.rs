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
//! `git diff` over a repository: the work tree against the index, the index
//! against `HEAD`, or one commit against another.

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;

use crate::diff::{file_diff, Side};
use crate::index::IndexEntry;
use crate::object::{frame, ObjectKind};
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::refs::resolve_head;
use crate::storage::{Storage, StorageError};

use super::error::RepoError;
use super::fast_forward::flatten;
use super::read_index::read_index;

/// What a diff compares.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiffOf {
    /// `git diff`: what is staged against the files under `prefix`.
    WorktreeAgainstIndex,
    /// `git diff --cached`: `HEAD`'s tree against what is staged.
    IndexAgainstHead,
    /// `git diff <a> <b>`.
    Commits(ObjectId, ObjectId),
}

/// The diff, as `git diff` prints it with renames off. A path whose only
/// change is its mode on disk is not seen: `Storage` gives no mode to read.
pub fn diff<S: Storage>(
    storage: &S,
    git_dir: &str,
    prefix: &str,
    of: DiffOf,
) -> Result<Vec<u8>, RepoError> {
    let mut out = Vec::new();
    match of {
        DiffOf::WorktreeAgainstIndex => {
            for entry in read_index(storage, git_dir)? {
                // A submodule's state is its own repository's; a conflict
                // stage is not a file to compare.
                if entry.mode == crate::tree::Mode::Submodule || entry.stage != 0 {
                    continue;
                }
                let old_content = blob(storage, git_dir, &entry.id)?;
                let old = Side { mode: entry.mode, id: entry.id, content: &old_content };
                let path = format!("{prefix}{}", entry.path);
                match storage.read(&path) {
                    Ok(now) => {
                        let (_, id) = frame(ObjectKind::Blob, &now);
                        if id != entry.id {
                            let new = Side { mode: entry.mode, id, content: &now };
                            file_diff(&mut out, entry.path.as_bytes(), Some(&old), Some(&new));
                        }
                    }
                    Err(StorageError::NotFound) => {
                        file_diff(&mut out, entry.path.as_bytes(), Some(&old), None);
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        }
        DiffOf::IndexAgainstHead => {
            let head = match resolve_head(storage, git_dir) {
                Some(commit) => flatten(storage, git_dir, &tree_of(storage, git_dir, &commit)?)?,
                None => Vec::new(),
            };
            let staged = read_index(storage, git_dir)?;
            pairs(storage, git_dir, &head, &staged, &mut out)?;
        }
        DiffOf::Commits(a, b) => {
            let old = flatten(storage, git_dir, &tree_of(storage, git_dir, &a)?)?;
            let new = flatten(storage, git_dir, &tree_of(storage, git_dir, &b)?)?;
            pairs(storage, git_dir, &old, &new, &mut out)?;
        }
    }
    Ok(out)
}

/// The diffs of two sorted path lists, walked together once.
fn pairs<S: Storage>(
    storage: &S,
    git_dir: &str,
    old: &[IndexEntry],
    new: &[IndexEntry],
    out: &mut Vec<u8>,
) -> Result<(), RepoError> {
    let (mut i, mut j) = (0usize, 0usize);
    while i < old.len() || j < new.len() {
        let order = match (old.get(i), new.get(j)) {
            (Some(o), Some(n)) => o.path.as_bytes().cmp(n.path.as_bytes()),
            (Some(_), None) => core::cmp::Ordering::Less,
            _ => core::cmp::Ordering::Greater,
        };
        match order {
            core::cmp::Ordering::Less => {
                let o = &old[i];
                let content = content(storage, git_dir, o)?;
                let side = Side { mode: o.mode, id: o.id, content: &content };
                file_diff(out, o.path.as_bytes(), Some(&side), None);
                i += 1;
            }
            core::cmp::Ordering::Greater => {
                let n = &new[j];
                let content = content(storage, git_dir, n)?;
                let side = Side { mode: n.mode, id: n.id, content: &content };
                file_diff(out, n.path.as_bytes(), None, Some(&side));
                j += 1;
            }
            core::cmp::Ordering::Equal => {
                let (o, n) = (&old[i], &new[j]);
                if o.id != n.id || o.mode != n.mode {
                    let oc = content(storage, git_dir, o)?;
                    let nc = content(storage, git_dir, n)?;
                    let os = Side { mode: o.mode, id: o.id, content: &oc };
                    let ns = Side { mode: n.mode, id: n.id, content: &nc };
                    file_diff(out, o.path.as_bytes(), Some(&os), Some(&ns));
                }
                i += 1;
                j += 1;
            }
        }
    }
    Ok(())
}

/// What a diff shows for an entry: a blob's bytes, or for a submodule the
/// line git shows in its place.
fn content<S: Storage>(storage: &S, git_dir: &str, e: &IndexEntry) -> Result<Vec<u8>, RepoError> {
    if e.mode == crate::tree::Mode::Submodule {
        return Ok(format!("Subproject commit {}\n", e.id.to_hex()).into_bytes());
    }
    blob(storage, git_dir, &e.id)
}

fn blob<S: Storage>(storage: &S, git_dir: &str, id: &ObjectId) -> Result<Vec<u8>, RepoError> {
    let (kind, content) = read_object(storage, git_dir, id)?;
    match kind {
        ObjectKind::Blob => Ok(content),
        _ => Err(RepoError::WrongKind),
    }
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
    Ok(crate::commit::parse(&body)?.tree)
}

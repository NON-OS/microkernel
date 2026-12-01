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

//! `git status`: where `HEAD` is, how the branch stands against its
//! upstream, a merge or rebase in progress, and what is staged, unmerged and
//! changed in the work tree; rendered as `git status -uno` prints it
//! (render.rs).
//!
//! Not read here: untracked files (git's `-uno`; listing them needs
//! .gitignore), the executable bit of a work tree file (`Storage` does not
//! report it), the inside of a submodule, and renames.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::index::IndexEntry;
use crate::object::{frame, ObjectKind};
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::refs::{read_head, resolve_head, Head};
use crate::storage::Storage;
use crate::tree::Mode;

use super::error::RepoError;
use super::fast_forward::flatten;
use super::merge::{read_merge_head, tree_of};
use super::read_index::read_index;
use super::rebase::read_rebase_state;

mod render;
mod tracking;

pub use render::render_status;

/// Where `HEAD` is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusHead {
    /// On a branch, named as after `refs/heads/`.
    Branch(String),
    Detached(ObjectId),
}

/// How a path differs between two of HEAD, the index and the work tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Added,
    Modified,
    Deleted,
}

/// Which sides of a conflict a path has, as git names the pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    BothDeleted,
    AddedByUs,
    DeletedByThem,
    AddedByThem,
    DeletedByUs,
    BothAdded,
    BothModified,
}

/// The branch against its upstream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tracking {
    /// The upstream as git shows it: `origin/main`, or a local branch.
    pub name: String,
    /// Commits only the branch has and only the upstream has; None when the
    /// upstream ref is gone.
    pub counts: Option<(usize, usize)>,
}

/// A rebase stopped here: what it is doing and what is left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RebaseStatus {
    /// Run as git's sequencer runs one (`rebase-merge/interactive`, which
    /// git writes and this rebase does not): git then lists what is done
    /// and left.
    pub interactive: bool,
    pub branch: String,
    pub onto: ObjectId,
    /// Each picked (or stopped at) commit and its subject, oldest first.
    pub done: Vec<(ObjectId, String)>,
    pub todo: Vec<(ObjectId, String)>,
}

/// Everything `render_status` prints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub head: StatusHead,
    /// No commit yet on the branch.
    pub unborn: bool,
    pub tracking: Option<Tracking>,
    pub merging: bool,
    pub rebase: Option<RebaseStatus>,
    /// The index against `HEAD`, by path.
    pub staged: Vec<(String, Change)>,
    pub unmerged: Vec<(String, Conflict)>,
    /// The work tree under `prefix` against the index, by path.
    pub unstaged: Vec<(String, Change)>,
}

pub fn status<S: Storage>(storage: &S, git_dir: &str, prefix: &str) -> Result<Status, RepoError> {
    let head = match read_head(storage, git_dir).ok_or(RepoError::NoHead)? {
        Head::Branch(b) => StatusHead::Branch(b),
        Head::Detached(id) => StatusHead::Detached(id),
    };
    let commit = resolve_head(storage, git_dir);
    let head_tree = match &commit {
        Some(c) => flatten(storage, git_dir, &tree_of(storage, git_dir, c)?)?,
        None => Vec::new(),
    };
    let index = read_index(storage, git_dir)?;
    let rebase = match read_rebase_state(storage, git_dir)? {
        Some(state) => Some(RebaseStatus {
            interactive: storage.exists(&format!("{git_dir}/rebase-merge/interactive")),
            branch: state.branch,
            onto: state.onto,
            done: subjects(storage, git_dir, &state.done)?,
            todo: subjects(storage, git_dir, &state.todo)?,
        }),
        None => None,
    };
    let tracking = match (&head, &commit, &rebase) {
        (StatusHead::Branch(b), Some(c), None) => tracking::tracking(storage, git_dir, b, c)?,
        _ => None,
    };
    Ok(Status {
        head,
        unborn: commit.is_none(),
        tracking,
        merging: read_merge_head(storage, git_dir)?.is_some(),
        rebase,
        staged: staged(&head_tree, &index),
        unmerged: unmerged(&index),
        unstaged: unstaged(storage, prefix, &index)?,
    })
}

fn subjects<S: Storage>(
    storage: &S,
    git_dir: &str,
    ids: &[ObjectId],
) -> Result<Vec<(ObjectId, String)>, RepoError> {
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let (kind, body) = read_object(storage, git_dir, id)?;
        if kind != ObjectKind::Commit {
            return Err(RepoError::WrongKind);
        }
        let message = crate::commit::parse(&body)?.message;
        out.push((*id, String::from(message.lines().next().unwrap_or(""))));
    }
    Ok(out)
}

/// Stage-0 entries against `HEAD`'s tree. A path with conflict stages is
/// listed as unmerged only.
fn staged(head: &[IndexEntry], index: &[IndexEntry]) -> Vec<(String, Change)> {
    let mut out = Vec::new();
    let conflicted = |p: &str| index.iter().any(|e| e.path == p && e.stage != 0);
    let (mut i, mut j) = (0, 0);
    let ours: Vec<&IndexEntry> = index.iter().filter(|e| e.stage == 0).collect();
    while i < head.len() || j < ours.len() {
        let order = match (head.get(i), ours.get(j)) {
            (Some(h), Some(o)) => h.path.as_bytes().cmp(o.path.as_bytes()),
            (Some(_), None) => core::cmp::Ordering::Less,
            _ => core::cmp::Ordering::Greater,
        };
        match order {
            core::cmp::Ordering::Less => {
                if !conflicted(&head[i].path) {
                    out.push((head[i].path.clone(), Change::Deleted));
                }
                i += 1;
            }
            core::cmp::Ordering::Greater => {
                out.push((ours[j].path.clone(), Change::Added));
                j += 1;
            }
            core::cmp::Ordering::Equal => {
                if head[i].id != ours[j].id || head[i].mode != ours[j].mode {
                    out.push((ours[j].path.clone(), Change::Modified));
                }
                i += 1;
                j += 1;
            }
        }
    }
    out
}

/// Paths with conflict stages, named by which stages they have.
fn unmerged(index: &[IndexEntry]) -> Vec<(String, Conflict)> {
    let mut out: Vec<(String, Conflict)> = Vec::new();
    let mut at = 0;
    while at < index.len() {
        let path = &index[at].path;
        let mut stages = [false; 4];
        let mut end = at;
        while end < index.len() && index[end].path == *path {
            stages[usize::from(index[end].stage.min(3))] = true;
            end += 1;
        }
        let conflict = match (stages[1], stages[2], stages[3]) {
            (true, true, true) => Some(Conflict::BothModified),
            (false, true, true) => Some(Conflict::BothAdded),
            (true, true, false) => Some(Conflict::DeletedByThem),
            (true, false, true) => Some(Conflict::DeletedByUs),
            (false, true, false) => Some(Conflict::AddedByUs),
            (false, false, true) => Some(Conflict::AddedByThem),
            (true, false, false) => Some(Conflict::BothDeleted),
            (false, false, false) => None,
        };
        if let Some(c) = conflict {
            out.push((path.clone(), c));
        }
        at = end;
    }
    out
}

/// Stage-0 entries against the work tree: gone, or holding other bytes.
fn unstaged<S: Storage>(
    storage: &S,
    prefix: &str,
    index: &[IndexEntry],
) -> Result<Vec<(String, Change)>, RepoError> {
    let mut out = Vec::new();
    for e in index.iter().filter(|e| e.stage == 0 && e.mode != Mode::Submodule) {
        let full = format!("{prefix}{}", e.path);
        if storage.is_dir(&full) || !storage.exists(&full) {
            out.push((e.path.clone(), Change::Deleted));
            continue;
        }
        let now = storage.read(&full)?;
        if frame(ObjectKind::Blob, &now).1 != e.id {
            out.push((e.path.clone(), Change::Modified));
        }
    }
    Ok(out)
}

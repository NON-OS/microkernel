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

//! `git rebase <upstream>`: replaying a branch's own commits on top of
//! another, as git's default (merge) backend does.
//!
//! Each commit is picked with the same three-way merge `git merge` uses
//! here: its parent's tree as the base, the rebased history so far as ours
//! (labelled `HEAD`), and the commit as theirs (labelled `<abbrev>
//! (<subject>)`, git's label, with a seven-character abbreviation). A pick
//! keeps the commit's author and message and takes the committer given, so
//! with the same committer and time git and this make the same ids. A
//! commit that becomes empty is dropped (git's `--empty=drop`), which also
//! drops a commit whose change upstream already has; a commit that was
//! empty to begin with is kept, as git keeps it.
//!
//! Not done here, and refused rather than done differently: a range
//! holding a merge commit (`MergesInRange`; git would drop merges and
//! linearise in its own order), and a commit with an `encoding` header
//! (`Encoding`; this does not re-encode one). Renames are not detected,
//! as in `merge`.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::commit::{encode, parse as parse_commit, Commit, Signature};
use crate::object::{frame, ObjectKind};
use crate::odb::{read_object, write_object};
use crate::oid::ObjectId;
use crate::refs::{read_head, resolve_head, set_head_branch, update_ref, Head};
use crate::storage::Storage;
use crate::tree::Mode;

use super::error::RepoError;
use super::fast_forward::{fast_forward, flatten, switch_tree, Forwarded};
use super::merge::{
    apply, check_paths, index_of, merge_bases, merge_trees, plan, read_merge_head, reset_to,
    tree_of,
};
use super::read_index::read_index;
use super::tree_build::write_tree;
use super::write_index::write_index;

mod state;

use state::write_rebase_state;
pub use state::{clear_rebase_state, read_picks, read_rebase_state, rebase_in_progress, State};

/// How a rebase, or one step of one, ended.
#[derive(Debug, PartialEq, Eq)]
pub enum RebaseOutcome {
    /// Upstream is already in the branch's history: nothing to do.
    UpToDate,
    /// The branch was in upstream's history and moved to it.
    FastForward(Forwarded),
    /// Every commit was replayed; the branch now points at `head`.
    Done { head: ObjectId, picked: usize, dropped: Vec<ObjectId> },
    /// Picking `at` left conflicts in the index and the work tree. Resolve
    /// and stage them, then continue; or skip that commit; or abort.
    Stopped { at: ObjectId, conflicts: usize, messages: Vec<String>, picked: usize },
}

/// Rebase the current branch onto `upstream`, the work tree under `prefix`.
///
/// Refused, with nothing changed: while a rebase or a merge is in progress;
/// when `HEAD` is detached; when anything is staged or any tracked file
/// has unstaged changes (git refuses both); for a range holding a merge or
/// a commit with an `encoding` header; and without `who` when a commit
/// would be made. Up to date and fast-forward need no one.
pub fn rebase<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    upstream: &ObjectId,
    who: Option<&Signature>,
) -> Result<RebaseOutcome, RepoError> {
    if rebase_in_progress(storage, git_dir) {
        return Err(RepoError::RebaseInProgress);
    }
    if read_merge_head(storage, git_dir)?.is_some() {
        return Err(RepoError::MergeInProgress);
    }
    let branch = match read_head(storage, git_dir).ok_or(RepoError::NoHead)? {
        Head::Branch(b) => b,
        Head::Detached(_) => return Err(RepoError::Detached),
    };
    let ours = resolve_head(storage, git_dir).ok_or(RepoError::NoHead)?;
    clean(storage, git_dir, prefix, &ours)?;
    let bases = merge_bases(storage, git_dir, &ours, upstream)?;
    if bases.contains(upstream) {
        return Ok(RebaseOutcome::UpToDate);
    }
    if bases.contains(&ours) {
        return Ok(RebaseOutcome::FastForward(fast_forward(storage, git_dir, prefix, upstream)?));
    }
    let todo = range(storage, git_dir, &ours, &bases)?;
    let who = who.ok_or(RepoError::NoIdentity)?;
    switch_tree(storage, git_dir, prefix, &ours, upstream)?;
    let mut state =
        State { branch, onto: *upstream, orig: ours, todo, done: Vec::new(), stopped: None };
    write_rebase_state(storage, git_dir, &state)?;
    detach(storage, git_dir, upstream)?;
    run(storage, git_dir, prefix, &mut state, Some(who), 0, Vec::new())
}

/// `git rebase --continue`: record the stopped commit from the index as
/// the person resolved it (dropped if it now changes nothing), then pick
/// the rest. `Unmerged` while any path still has conflict stages.
pub fn rebase_continue<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    who: Option<&Signature>,
) -> Result<RebaseOutcome, RepoError> {
    let mut state = read_rebase_state(storage, git_dir)?.ok_or(RepoError::NoRebase)?;
    let mut picked = 0;
    let mut dropped = Vec::new();
    if let Some(at) = state.stopped {
        let staged = read_index(storage, git_dir)?;
        if staged.iter().any(|e| e.stage != 0) {
            return Err(RepoError::Unmerged);
        }
        let who = who.ok_or(RepoError::NoIdentity)?;
        let head = resolve_head(storage, git_dir).ok_or(RepoError::NoHead)?;
        let tree = write_tree(storage, git_dir, &staged)?;
        if tree == tree_of(storage, git_dir, &head)? {
            dropped.push(at);
        } else {
            let original = commit_of(storage, git_dir, &at)?;
            let id = record(storage, git_dir, tree, head, &original, who)?;
            detach(storage, git_dir, &id)?;
            picked += 1;
        }
        state.stopped = None;
        write_rebase_state(storage, git_dir, &state)?;
    }
    run(storage, git_dir, prefix, &mut state, who, picked, dropped)
}

/// `git rebase --skip`: put the index and work tree back as `HEAD` has
/// them, leaving the stopped commit out, then pick the rest.
pub fn rebase_skip<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    who: Option<&Signature>,
) -> Result<RebaseOutcome, RepoError> {
    let mut state = read_rebase_state(storage, git_dir)?.ok_or(RepoError::NoRebase)?;
    let head = resolve_head(storage, git_dir).ok_or(RepoError::NoHead)?;
    reset_to(storage, git_dir, prefix, &tree_of(storage, git_dir, &head)?)?;
    let dropped = state.stopped.take().into_iter().collect();
    write_rebase_state(storage, git_dir, &state)?;
    run(storage, git_dir, prefix, &mut state, who, 0, dropped)
}

/// `git rebase --abort`: the branch, `HEAD`, the index and the work tree
/// put back as they were before the rebase. Answers how many files were
/// written or removed.
pub fn rebase_abort<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
) -> Result<usize, RepoError> {
    let state = read_rebase_state(storage, git_dir)?.ok_or(RepoError::NoRebase)?;
    let touched = reset_to(storage, git_dir, prefix, &tree_of(storage, git_dir, &state.orig)?)?;
    update_ref(storage, git_dir, &state.branch, &state.orig)?;
    set_head_branch(storage, git_dir, &state.branch)?;
    clear_rebase_state(storage, git_dir)?;
    Ok(touched)
}

/// Pick each commit left, recording progress after each, until one stops
/// or none is left; then move the branch to the result and put `HEAD` back
/// on it.
fn run<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    state: &mut State,
    who: Option<&Signature>,
    mut picked: usize,
    mut dropped: Vec<ObjectId>,
) -> Result<RebaseOutcome, RepoError> {
    if !state.todo.is_empty() && who.is_none() {
        return Err(RepoError::NoIdentity);
    }
    while let Some(&next) = state.todo.first() {
        let head = resolve_head(storage, git_dir).ok_or(RepoError::NoHead)?;
        let who = who.ok_or(RepoError::NoIdentity)?;
        let outcome = pick(storage, git_dir, prefix, &head, &next, who)?;
        state.todo.remove(0);
        state.done.push(next);
        match outcome {
            Pick::Made(id) => {
                detach(storage, git_dir, &id)?;
                picked += 1;
            }
            Pick::Dropped => dropped.push(next),
            Pick::Conflicted { conflicts, messages } => {
                state.stopped = Some(next);
                write_rebase_state(storage, git_dir, state)?;
                return Ok(RebaseOutcome::Stopped { at: next, conflicts, messages, picked });
            }
        }
        write_rebase_state(storage, git_dir, state)?;
    }
    let head = resolve_head(storage, git_dir).ok_or(RepoError::NoHead)?;
    update_ref(storage, git_dir, &state.branch, &head)?;
    set_head_branch(storage, git_dir, &state.branch)?;
    clear_rebase_state(storage, git_dir)?;
    Ok(RebaseOutcome::Done { head, picked, dropped })
}

enum Pick {
    Made(ObjectId),
    Dropped,
    Conflicted { conflicts: usize, messages: Vec<String> },
}

/// Replay `commit` on `head`, whose tree the index and the work tree hold.
fn pick<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    head: &ObjectId,
    commit: &ObjectId,
    who: &Signature,
) -> Result<Pick, RepoError> {
    let original = commit_of(storage, git_dir, commit)?;
    let base_tree = match original.parents.as_slice() {
        [] => None,
        [parent] => Some(tree_of(storage, git_dir, parent)?),
        _ => return Err(RepoError::MergesInRange),
    };
    let base = match &base_tree {
        Some(t) => flatten(storage, git_dir, t)?,
        None => Vec::new(),
    };
    let head_tree = tree_of(storage, git_dir, head)?;
    let ours = flatten(storage, git_dir, &head_tree)?;
    let theirs = flatten(storage, git_dir, &original.tree)?;
    let hex = commit.to_hex();
    let subject = original.message.lines().next().unwrap_or("");
    let label = format!("{} ({subject})", &hex[..7]);
    let merged = merge_trees(storage, git_dir, &base, &ours, &theirs, "HEAD", &label)?;
    check_paths(&merged)?;
    let staged = read_index(storage, git_dir)?;
    let changes = plan(storage, git_dir, prefix, &merged, &ours)?;
    apply(storage, prefix, &changes)?;
    let index = index_of(storage, git_dir, &merged, &staged)?;
    write_index(storage, git_dir, &index)?;
    if merged.conflicts > 0 {
        return Ok(Pick::Conflicted { conflicts: merged.conflicts, messages: merged.messages });
    }
    let tree = write_tree(storage, git_dir, &index)?;
    let was_empty = base_tree.is_some_and(|t| t == original.tree);
    if tree == head_tree && !was_empty {
        return Ok(Pick::Dropped);
    }
    Ok(Pick::Made(record(storage, git_dir, tree, *head, &original, who)?))
}

/// The commit for `tree` on `parent`, with `original`'s author and message.
fn record<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    tree: ObjectId,
    parent: ObjectId,
    original: &Commit,
    who: &Signature,
) -> Result<ObjectId, RepoError> {
    let commit = Commit {
        tree,
        parents: Vec::from([parent]),
        author: original.author.clone(),
        committer: who.clone(),
        message: original.message.clone(),
    };
    Ok(write_object(storage, git_dir, ObjectKind::Commit, &encode(&commit))?)
}

fn commit_of<S: Storage>(storage: &S, git_dir: &str, id: &ObjectId) -> Result<Commit, RepoError> {
    let (kind, body) = read_object(storage, git_dir, id)?;
    if kind != ObjectKind::Commit {
        return Err(RepoError::WrongKind);
    }
    Ok(parse_commit(&body)?)
}

/// `HEAD` detached at `id`, as git holds it through a rebase.
fn detach<S: Storage>(storage: &mut S, git_dir: &str, id: &ObjectId) -> Result<(), RepoError> {
    storage.write(&format!("{git_dir}/HEAD"), format!("{}\n", id.to_hex()).as_bytes())?;
    Ok(())
}

/// The index is `commit`'s tree and every tracked file holds what the
/// index records: nothing staged, nothing unstaged.
fn clean<S: Storage>(
    storage: &S,
    git_dir: &str,
    prefix: &str,
    commit: &ObjectId,
) -> Result<(), RepoError> {
    let head = flatten(storage, git_dir, &tree_of(storage, git_dir, commit)?)?;
    let staged = read_index(storage, git_dir)?;
    let same = staged.len() == head.len()
        && staged
            .iter()
            .zip(&head)
            .all(|(a, b)| a.path == b.path && a.id == b.id && a.mode == b.mode && a.stage == 0);
    if !same {
        return Err(RepoError::LocalChanges);
    }
    for e in staged.iter().filter(|e| e.mode != Mode::Submodule) {
        let now =
            storage.read(&format!("{prefix}{}", e.path)).map_err(|_| RepoError::LocalChanges)?;
        if frame(ObjectKind::Blob, &now).1 != e.id {
            return Err(RepoError::LocalChanges);
        }
    }
    Ok(())
}

/// The commits to replay, oldest first: from `head` back along its only
/// parent until a merge base (or the root, for unrelated histories).
fn range<S: Storage>(
    storage: &S,
    git_dir: &str,
    head: &ObjectId,
    bases: &[ObjectId],
) -> Result<Vec<ObjectId>, RepoError> {
    let mut out = Vec::new();
    let mut at = *head;
    while !bases.contains(&at) {
        let (kind, body) = read_object(storage, git_dir, &at)?;
        if kind != ObjectKind::Commit {
            return Err(RepoError::WrongKind);
        }
        if has_encoding(&body) {
            return Err(RepoError::Encoding);
        }
        let commit = parse_commit(&body)?;
        out.push(at);
        match commit.parents.as_slice() {
            [] => break,
            [parent] => at = *parent,
            _ => return Err(RepoError::MergesInRange),
        }
    }
    out.reverse();
    Ok(out)
}

/// Whether a commit's headers name an `encoding`.
fn has_encoding(body: &[u8]) -> bool {
    body.split(|b| *b == b'\n').take_while(|l| !l.is_empty()).any(|l| l.starts_with(b"encoding "))
}

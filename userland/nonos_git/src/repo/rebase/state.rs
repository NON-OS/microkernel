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

//! A rebase's state, kept where git keeps it (`.git/rebase-merge`) and in
//! the files git reads, so git sees a rebase stopped here as in progress and
//! can abort it: `head-name`, `onto`, `orig-head`, `git-rebase-todo`,
//! `done`, `msgnum`, `end`, and `stopped-sha` with `REBASE_HEAD` while
//! stopped. Every id is written in full; a todo line is
//! `pick <id> <subject>` and only `pick` is read back.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::commit::parse as parse_commit;
use crate::object::ObjectKind;
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::refs::is_valid_ref_name;
use crate::storage::{Storage, StorageError};

use super::super::error::RepoError;

const DIR: &str = "rebase-merge";
const FILES: [&str; 8] =
    ["head-name", "onto", "orig-head", "git-rebase-todo", "done", "msgnum", "end", "stopped-sha"];

/// Where a rebase stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// The branch being rebased, as after `refs/heads/`.
    pub branch: String,
    pub onto: ObjectId,
    /// Where the branch was before the rebase; `--abort` returns to it.
    pub orig: ObjectId,
    /// Commits still to pick, oldest first.
    pub todo: Vec<ObjectId>,
    /// Commits picked, dropped or stopped at, oldest first.
    pub done: Vec<ObjectId>,
    /// The commit whose pick stopped for conflicts, if one did.
    pub stopped: Option<ObjectId>,
}

/// Whether a rebase is in progress: git's own test, the directory.
pub fn rebase_in_progress<S: Storage>(storage: &S, git_dir: &str) -> bool {
    storage.exists(&format!("{git_dir}/{DIR}"))
}

fn id_file<S: Storage>(storage: &S, path: &str) -> Result<ObjectId, RepoError> {
    let body = storage.read(path).map_err(|_| RepoError::RebaseState)?;
    let line = body.strip_suffix(b"\n").ok_or(RepoError::RebaseState)?;
    core::str::from_utf8(line).ok().and_then(ObjectId::from_hex).ok_or(RepoError::RebaseState)
}

fn picks(body: &[u8]) -> Result<Vec<ObjectId>, RepoError> {
    let mut out = Vec::new();
    // Blank lines and comments are allowed in git's todo and skipped.
    for line in body.split(|b| *b == b'\n').filter(|l| !l.is_empty() && l[0] != b'#') {
        let rest = line.strip_prefix(b"pick ").ok_or(RepoError::RebaseState)?;
        let hex = rest.get(..40).ok_or(RepoError::RebaseState)?;
        if rest.len() > 40 && rest[40] != b' ' {
            return Err(RepoError::RebaseState);
        }
        let id = core::str::from_utf8(hex).ok().and_then(ObjectId::from_hex);
        out.push(id.ok_or(RepoError::RebaseState)?);
    }
    Ok(out)
}

/// The state, or None when no rebase is in progress. Any file that does not
/// read as written here is `RebaseState`, and nothing is guessed.
pub fn read_rebase_state<S: Storage>(
    storage: &S,
    git_dir: &str,
) -> Result<Option<State>, RepoError> {
    if !rebase_in_progress(storage, git_dir) {
        return Ok(None);
    }
    let dir = format!("{git_dir}/{DIR}");
    let head = storage.read(&format!("{dir}/head-name")).map_err(|_| RepoError::RebaseState)?;
    let branch = head
        .strip_prefix(b"refs/heads/")
        .and_then(|b| b.strip_suffix(b"\n"))
        .and_then(|b| core::str::from_utf8(b).ok())
        .filter(|b| is_valid_ref_name(b))
        .ok_or(RepoError::RebaseState)?;
    let todo =
        storage.read(&format!("{dir}/git-rebase-todo")).map_err(|_| RepoError::RebaseState)?;
    let done = storage.read(&format!("{dir}/done")).map_err(|_| RepoError::RebaseState)?;
    let stopped = match storage.exists(&format!("{dir}/stopped-sha")) {
        true => Some(id_file(storage, &format!("{dir}/stopped-sha"))?),
        false => None,
    };
    Ok(Some(State {
        branch: String::from(branch),
        onto: id_file(storage, &format!("{dir}/onto"))?,
        orig: id_file(storage, &format!("{dir}/orig-head"))?,
        todo: picks(&todo)?,
        done: picks(&done)?,
        stopped,
    }))
}

fn subject<S: Storage>(storage: &S, git_dir: &str, id: &ObjectId) -> Result<String, RepoError> {
    let (kind, body) = read_object(storage, git_dir, id)?;
    if kind != ObjectKind::Commit {
        return Err(RepoError::WrongKind);
    }
    let message = parse_commit(&body)?.message;
    Ok(String::from(message.lines().next().unwrap_or("")))
}

fn list<S: Storage>(storage: &S, git_dir: &str, ids: &[ObjectId]) -> Result<String, RepoError> {
    let mut out = String::new();
    for id in ids {
        out.push_str(&format!("pick {} {}\n", id.to_hex(), subject(storage, git_dir, id)?));
    }
    Ok(out)
}

/// Write `state` whole, and `REBASE_HEAD` while stopped.
pub fn write_rebase_state<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    state: &State,
) -> Result<(), RepoError> {
    let dir = format!("{git_dir}/{DIR}");
    storage.create_dir_all(&dir)?;
    let todo = list(storage, git_dir, &state.todo)?;
    let done = list(storage, git_dir, &state.done)?;
    let end = state.todo.len() + state.done.len();
    storage
        .write(&format!("{dir}/head-name"), format!("refs/heads/{}\n", state.branch).as_bytes())?;
    storage.write(&format!("{dir}/onto"), format!("{}\n", state.onto.to_hex()).as_bytes())?;
    storage.write(&format!("{dir}/orig-head"), format!("{}\n", state.orig.to_hex()).as_bytes())?;
    storage.write(&format!("{dir}/git-rebase-todo"), todo.as_bytes())?;
    storage.write(&format!("{dir}/done"), done.as_bytes())?;
    storage.write(&format!("{dir}/msgnum"), format!("{}\n", state.done.len()).as_bytes())?;
    storage.write(&format!("{dir}/end"), format!("{end}\n").as_bytes())?;
    match &state.stopped {
        Some(id) => {
            let line = format!("{}\n", id.to_hex());
            storage.write(&format!("{dir}/stopped-sha"), line.as_bytes())?;
            storage.write(&format!("{git_dir}/REBASE_HEAD"), line.as_bytes())?;
        }
        None => {
            gone(storage, &format!("{dir}/stopped-sha"))?;
            gone(storage, &format!("{git_dir}/REBASE_HEAD"))?;
        }
    }
    Ok(())
}

fn gone<S: Storage>(storage: &mut S, path: &str) -> Result<(), RepoError> {
    match storage.remove_file(path) {
        Ok(()) | Err(StorageError::NotFound) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// Remove the state: each file written here, then the directory. Anything
/// else found in it (another tool's) leaves the directory, and the rebase
/// reads as still in progress, rather than being deleted unread.
pub fn clear_rebase_state<S: Storage>(storage: &mut S, git_dir: &str) -> Result<(), RepoError> {
    let dir = format!("{git_dir}/{DIR}");
    for name in FILES {
        gone(storage, &format!("{dir}/{name}"))?;
    }
    gone(storage, &format!("{git_dir}/REBASE_HEAD"))?;
    match storage.remove_dir(&dir) {
        Ok(()) | Err(StorageError::NotFound) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

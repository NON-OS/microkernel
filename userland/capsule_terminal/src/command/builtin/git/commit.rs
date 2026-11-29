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
//! `git commit -m <message>`

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use nonos_git::{
    commit, nothing_to_commit, read_head, read_index, resolve_head, write_tree, CommitRequest,
    Head, ObjectId, RepoError,
};

use crate::command::output::Output;
use crate::git::VfsStorage;
use crate::term::state::State;

use super::repo::{storage, GIT_DIR};

pub(super) fn run(state: &mut State, message: &[u8]) {
    if message.is_empty() {
        say(state, "Aborting commit due to empty commit message.");
        return;
    }
    let mut s = storage(state);
    // What would be recorded comes first: git says "nothing to commit"
    // before it asks who is committing.
    let tree = match staged_tree(&mut s) {
        Ok(Some(tree)) => tree,
        Ok(None) => {
            let initial = resolve_head(&s, GIT_DIR).is_none();
            say(
                state,
                if initial {
                    "nothing to commit (create/copy files and use \"git add\" to track)"
                } else {
                    "nothing to commit, working tree clean"
                },
            );
            return;
        }
        Err(e) => return failed(state, e),
    };
    let Some(who) = super::identity::signature(state) else { return };
    let mut text = String::from_utf8_lossy(message).into_owned();
    text.push('\n');
    let request = CommitRequest { tree, author: who.clone(), committer: who, message: text };
    match commit(&mut s, GIT_DIR, &request) {
        Ok(id) => {
            let branch = match read_head(&s, GIT_DIR) {
                Some(Head::Branch(b)) => b,
                _ => String::from("detached HEAD"),
            };
            let mut line = Vec::from(&b"["[..]);
            line.extend_from_slice(branch.as_bytes());
            line.push(b' ');
            line.extend_from_slice(&id.to_hex().as_bytes()[..7]);
            line.extend_from_slice(b"] ");
            line.extend_from_slice(message);
            Output::new(&mut state.scrollback).writeln(&line);
        }
        Err(e) => failed(state, e),
    }
}

/// The tree the index describes, or None when committing it would record
/// nothing new (`nothing_to_commit`).
fn staged_tree(s: &mut VfsStorage) -> Result<Option<ObjectId>, RepoError> {
    let entries = read_index(s, GIT_DIR)?;
    let tree = write_tree(s, GIT_DIR, &entries)?;
    Ok((!nothing_to_commit(s, GIT_DIR, &tree)?).then_some(tree))
}

/// Why a commit was not made, in git's words where git has them.
fn failed(state: &mut State, e: RepoError) {
    let why = match e {
        RepoError::Unmerged => {
            "error: Committing is not possible because you have unmerged files.\n\
             hint: Fix them up in the work tree, and then use 'git add <file>'\n\
             hint: as appropriate to mark resolution and make a commit.\n\
             fatal: Exiting because of an unresolved conflict."
        }
        RepoError::NoHead => "fatal: not a git repository (HEAD is missing or unreadable)",
        RepoError::Index(_) => "fatal: index file corrupt",
        RepoError::Storage(_) => "fatal: unable to read or write the repository",
        RepoError::Odb(_) | RepoError::Tree(_) | RepoError::Commit(_) | RepoError::WrongKind => {
            "fatal: the repository's objects are damaged"
        }
        _ => "fatal: the commit could not be made",
    };
    for line in why.split('\n') {
        say(state, line);
    }
}

fn say(state: &mut State, text: &str) {
    Output::new(&mut state.scrollback).writeln(text.as_bytes());
}

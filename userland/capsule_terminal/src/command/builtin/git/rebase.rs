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

//! `git rebase <upstream>`, `--continue`, `--skip` and `--abort`.

extern crate alloc;

use alloc::format;

use nonos_git::{rebase, rebase_abort, rebase_continue, rebase_skip, resolve_rev, RepoError};

use crate::command::output::Output;
use crate::term::state::State;

use super::repo::{storage, GIT_DIR};

#[path = "rebase_finish.rs"]
mod finish;
use finish::finish;

pub(in crate::command::builtin::git) fn run(state: &mut State, argv: &[&[u8]]) {
    let mut s = storage(state);
    match argv {
        [b"--abort"] => match rebase_abort(&mut s, GIT_DIR, "") {
            // git says nothing when an abort succeeds.
            Ok(_) => {}
            Err(e) => refused(state, e),
        },
        [b"--continue"] | [b"--skip"] => {
            let who = super::identity::lookup(state);
            let result = match argv[0] {
                b"--continue" => rebase_continue(&mut s, GIT_DIR, "", who.as_ref().ok()),
                _ => rebase_skip(&mut s, GIT_DIR, "", who.as_ref().ok()),
            };
            finish(state, result, &who);
        }
        [name] if !name.starts_with(b"-") => {
            let Ok(name) = core::str::from_utf8(name) else {
                usage(state);
                return;
            };
            let Some(upstream) = resolve_rev(&s, GIT_DIR, name) else {
                let line = format!("fatal: invalid upstream '{name}'");
                Output::new(&mut state.scrollback).writeln(line.as_bytes());
                return;
            };
            // Up to date and a fast-forward need no identity; a replayed
            // commit does, and is refused for want of one before anything
            // is written.
            let who = super::identity::lookup(state);
            let result = rebase(&mut s, GIT_DIR, "", &upstream, who.as_ref().ok());
            finish(state, result, &who);
        }
        _ => usage(state),
    }
}

fn refused(state: &mut State, e: RepoError) {
    let why: &[u8] = match e {
        RepoError::NoRebase => b"fatal: No rebase in progress?",
        RepoError::RebaseInProgress => {
            b"git rebase: a rebase is in progress; use --continue, --skip or --abort"
        }
        RepoError::LocalChanges => {
            b"error: cannot rebase: You have unstaged or staged changes; commit them first"
        }
        RepoError::Unmerged => {
            b"git rebase: resolve each conflict and git add the file, then run git rebase --continue"
        }
        RepoError::MergeInProgress => {
            b"git rebase: a merge is in progress; commit it or run git merge --abort"
        }
        RepoError::Detached => b"git rebase: HEAD is not on a branch",
        RepoError::MergesInRange => {
            b"git rebase: the commits to rebase include a merge; not supported yet"
        }
        RepoError::Encoding => b"git rebase: a commit to rebase names an encoding; not supported yet",
        RepoError::PathClash => b"git rebase: a file and a directory share a path; not supported yet",
        RepoError::RebaseState => b"git rebase: the state in .git/rebase-merge could not be read",
        RepoError::NoIdentity => b"git rebase: no identity to commit as; set user.name and user.email",
        _ => b"git rebase: the repository could not be read or written",
    };
    Output::new(&mut state.scrollback).writeln(why);
}

fn usage(state: &mut State) {
    Output::new(&mut state.scrollback)
        .writeln(b"usage: git rebase <upstream> | --continue | --skip | --abort");
}

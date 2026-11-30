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
use alloc::string::String;

use nonos_git::{
    parse_commit, read_head, read_object, rebase, rebase_abort, rebase_continue, rebase_skip,
    resolve_rev, Head, IdentityError, ObjectId, RebaseOutcome, RepoError, Signature,
};

use crate::command::output::Output;
use crate::term::state::State;

use super::repo::{storage, GIT_DIR};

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

fn finish(
    state: &mut State,
    result: Result<RebaseOutcome, RepoError>,
    who: &Result<Signature, IdentityError>,
) {
    if let (Err(RepoError::NoIdentity), Err(why)) = (&result, who) {
        super::identity::explain(state, why);
        return;
    }
    let branch = match read_head(&storage(state), GIT_DIR) {
        Some(Head::Branch(b)) => b,
        _ => String::new(),
    };
    match result {
        Ok(RebaseOutcome::UpToDate) => {
            let line = format!("Current branch {branch} is up to date.");
            Output::new(&mut state.scrollback).writeln(line.as_bytes());
        }
        Ok(RebaseOutcome::FastForward(_)) | Ok(RebaseOutcome::Done { .. }) => {
            let line = format!("Successfully rebased and updated refs/heads/{branch}.");
            Output::new(&mut state.scrollback).writeln(line.as_bytes());
        }
        Ok(RebaseOutcome::Stopped { at, messages, .. }) => {
            let what = applying(state, &at);
            let mut out = Output::new(&mut state.scrollback);
            for m in messages {
                out.writeln(m.as_bytes());
            }
            out.writeln(format!("error: could not apply {what}").as_bytes());
            for hint in [
                "hint: Resolve all conflicts manually, mark them as resolved with",
                "hint: \"git add <conflicted_files>\", then run \"git rebase --continue\".",
                "hint: You can instead skip this commit: run \"git rebase --skip\".",
                "hint: To abort and get back to the state before \"git rebase\", run \"git rebase --abort\".",
            ] {
                out.writeln(hint.as_bytes());
            }
            out.writeln(format!("Could not apply {what}").as_bytes());
        }
        Err(e) => refused(state, e),
    }
}

/// `<abbrev>... <subject>`, as git names the commit it could not apply.
fn applying(state: &mut State, at: &ObjectId) -> String {
    let hex = at.to_hex();
    let subject = read_object(&storage(state), GIT_DIR, at)
        .ok()
        .and_then(|(_, body)| parse_commit(&body).ok())
        .map(|c| String::from(c.message.lines().next().unwrap_or("")))
        .unwrap_or_default();
    format!("{}... {subject}", &hex[..7])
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

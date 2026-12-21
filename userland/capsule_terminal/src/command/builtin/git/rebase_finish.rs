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
//! The ink of the duration beside a command block.
//! What `git rebase` says once it has run: up to date, rebased, or stopped
//! on a commit it could not apply, named as git names it (rebase).

extern crate alloc;

use alloc::format;
use alloc::string::String;

use nonos_git::{
    parse_commit, read_head, read_object, Head, IdentityError, ObjectId, RebaseOutcome, RepoError,
    Signature,
};

use crate::command::output::Output;
use crate::term::state::State;

use super::super::repo::{storage, GIT_DIR};

use super::refused;

pub(super) fn finish(
    state: &mut State,
    result: Result<RebaseOutcome, RepoError>,
    who: &Result<Signature, IdentityError>,
) {
    if let (Err(RepoError::NoIdentity), Err(why)) = (&result, who) {
        super::super::identity::explain(state, why);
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

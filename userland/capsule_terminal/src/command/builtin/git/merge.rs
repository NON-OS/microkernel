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
//! `git merge <commit>` and `git merge --abort`

extern crate alloc;

use alloc::format;
use alloc::string::String;

use nonos_git::{abort_merge, merge, resolve_rev, MergeOutcome, RepoError};

use crate::command::output::Output;
use crate::term::state::State;

use super::repo::{storage, GIT_DIR};

pub(in crate::command::builtin::git) fn run(state: &mut State, argv: &[&[u8]]) {
    let mut s = storage(state);
    match argv {
        [b"--abort"] => {
            let line = match abort_merge(&mut s, GIT_DIR, "") {
                Ok(n) => format!("Merge aborted; {n} paths restored."),
                Err(RepoError::NoHead) => String::from("git merge: there is no merge to abort"),
                Err(_) => String::from("git merge: the repository could not be restored"),
            };
            Output::new(&mut state.scrollback).writeln(line.as_bytes());
        }
        [name] if !name.starts_with(b"-") => {
            let Ok(name) = core::str::from_utf8(name) else {
                usage(state);
                return;
            };
            let Some(theirs) = resolve_rev(&s, GIT_DIR, name) else {
                let line = format!("git merge: {name} - not something we can merge");
                Output::new(&mut state.scrollback).writeln(line.as_bytes());
                return;
            };
            // A fast-forward needs no identity; a merge commit does, and is
            // refused for want of one before anything is written.
            let who = super::identity::lookup(state);
            let result = merge(&mut s, GIT_DIR, "", &theirs, name, who.as_ref().ok());
            if let (Err(RepoError::NoIdentity), Err(why)) = (&result, &who) {
                super::identity::explain(state, why);
                return;
            }
            let mut out = Output::new(&mut state.scrollback);
            match result {
                Ok(MergeOutcome::AlreadyUpToDate) => out.writeln(b"Already up to date."),
                Ok(MergeOutcome::FastForward(f)) => {
                    let (a, b) = (f.from.to_hex(), f.to.to_hex());
                    let line = format!("Updating {}..{}\nFast-forward", &a[..7], &b[..7]);
                    for l in line.lines() {
                        out.writeln(l.as_bytes());
                    }
                }
                Ok(MergeOutcome::Merged { messages, .. }) => {
                    for m in messages {
                        out.writeln(m.as_bytes());
                    }
                    out.writeln(b"Merge made by the 'ort' strategy.");
                }
                Ok(MergeOutcome::Conflicted { messages, .. }) => {
                    for m in messages {
                        out.writeln(m.as_bytes());
                    }
                    out.writeln(
                        b"Automatic merge failed; fix conflicts and then commit the result.",
                    );
                }
                Err(e) => {
                    let why: &[u8] = match e {
                        RepoError::LocalChanges => {
                            b"git merge: your local changes would be overwritten; commit or remove them first"
                        }
                        RepoError::MergeInProgress => {
                            b"git merge: a merge is in progress; commit it or run git merge --abort"
                        }
                        RepoError::Unrelated => b"git merge: refusing to merge unrelated histories",
                        RepoError::CrissCross => {
                            b"git merge: more than one merge base (criss-cross history); not supported yet"
                        }
                        RepoError::PathClash => b"git merge: a file and a directory share a path; not supported yet",
                        RepoError::Detached => b"git merge: HEAD is not on a branch",
                        _ => b"git merge: the repository could not be read or written",
                    };
                    out.writeln(why);
                }
            }
        }
        _ => usage(state),
    }
}

fn usage(state: &mut State) {
    Output::new(&mut state.scrollback).writeln(b"usage: git merge <commit> | --abort");
}

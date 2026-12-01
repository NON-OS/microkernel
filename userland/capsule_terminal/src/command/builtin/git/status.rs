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
//! `git status`: as `git status -uno` prints it (nonos_git::render_status).
//! Untracked files are not listed: that needs .gitignore, which is not
//! read yet, so `-u` is refused rather than listing what git would ignore.

use nonos_git::{render_status, status, RepoError};

use crate::command::output::Output;
use crate::term::state::State;

use super::repo::{storage, GIT_DIR};

pub(super) fn run(state: &mut State, argv: &[&[u8]]) {
    let s = storage(state);
    let result = match argv {
        [] | [b"-uno"] | [b"--untracked-files=no"] => status(&s, GIT_DIR, ""),
        [a] if a.starts_with(b"-u") || a.starts_with(b"--untracked-files") => {
            Output::new(&mut state.scrollback).writeln(
                b"git status: untracked files are not listed yet (.gitignore is not read)",
            );
            return;
        }
        _ => {
            Output::new(&mut state.scrollback).writeln(b"usage: git status [-uno]");
            return;
        }
    };
    let mut out = Output::new(&mut state.scrollback);
    match result {
        Ok(st) => {
            // Blank lines are part of git's layout and are kept.
            for line in render_status(&st).lines() {
                out.writeln(line.as_bytes());
            }
        }
        Err(RepoError::NotARepository) | Err(RepoError::NoHead) => {
            out.writeln(b"fatal: not a git repository (or any of the parent directories): .git")
        }
        Err(RepoError::RebaseState) => {
            out.writeln(b"git status: the rebase state in .git/rebase-merge could not be read")
        }
        Err(_) => out.writeln(b"git status: the repository could not be read"),
    }
}

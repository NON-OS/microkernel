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
//! `git diff [--cached] [<a> <b>]`

extern crate alloc;

use alloc::format;

use nonos_git::{diff_repo, resolve_rev, DiffOf};

use crate::command::output::Output;
use crate::term::state::State;

use super::repo::{storage, GIT_DIR};

pub(in crate::command::builtin::git) fn run(state: &mut State, argv: &[&[u8]]) {
    let s = storage(state);
    let names: Option<(&str, &str)> = match argv {
        [] | [b"--cached"] | [b"--staged"] => None,
        [a, b] => match (core::str::from_utf8(a), core::str::from_utf8(b)) {
            (Ok(a), Ok(b)) => Some((a, b)),
            _ => {
                usage(state);
                return;
            }
        },
        _ => {
            usage(state);
            return;
        }
    };
    let of = match (argv, names) {
        ([], _) => DiffOf::WorktreeAgainstIndex,
        (_, None) => DiffOf::IndexAgainstHead,
        (_, Some((a, b))) => {
            let (Some(x), Some(y)) = (resolve_rev(&s, GIT_DIR, a), resolve_rev(&s, GIT_DIR, b))
            else {
                let line = format!("git diff: no commit named {a} or {b}");
                Output::new(&mut state.scrollback).writeln(line.as_bytes());
                return;
            };
            DiffOf::Commits(x, y)
        }
    };
    let mut out = Output::new(&mut state.scrollback);
    match diff_repo(&s, GIT_DIR, "", of) {
        Ok(text) => {
            // Each line ends in '\n'; the last split piece is that end, not a line.
            let body = text.strip_suffix(b"\n").unwrap_or(&text);
            if !body.is_empty() {
                for line in body.split(|b| *b == b'\n') {
                    out.writeln(line);
                }
            }
        }
        Err(_) => out.writeln(b"git diff: the repository could not be read"),
    }
}

fn usage(state: &mut State) {
    Output::new(&mut state.scrollback).writeln(b"usage: git diff [--cached | <commit> <commit>]");
}

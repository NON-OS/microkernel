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
//! `git pull [--ff-only]`: only a fast-forward is offered, so both forms
//! do the same and say so when the branch cannot be moved forward.

extern crate alloc;

use alloc::format;

use nonos_git::pull_ff;

use crate::command::output::Output;
use crate::term::state::State;

use super::origin::{origin, say_fetch_failure};
use super::repo::{storage, GIT_DIR};

pub(in crate::command::builtin::git) fn run(state: &mut State, argv: &[&[u8]]) {
    if !matches!(argv, [] | [b"--ff-only"]) {
        Output::new(&mut state.scrollback).writeln(b"usage: git pull [--ff-only]");
        return;
    }
    let mut s = storage(state);
    let Some(mut transport) = origin(state, &s, "git pull") else {
        return;
    };
    match pull_ff(&mut transport, &mut s, GIT_DIR, "", "origin") {
        Ok((_, fwd)) if fwd.from == fwd.to => {
            Output::new(&mut state.scrollback).writeln(b"Already up to date.");
        }
        Ok((_, fwd)) => {
            let (from, to) = (fwd.from.to_hex(), fwd.to.to_hex());
            let line = format!(
                "Fast-forward {}..{}: {} written, {} removed, over {}",
                &from[..12],
                &to[..12],
                fwd.written,
                fwd.removed,
                transport.route().name()
            );
            Output::new(&mut state.scrollback).writeln(line.as_bytes());
        }
        Err(e) => say_fetch_failure(state, "git pull", e, transport.refusal()),
    }
}

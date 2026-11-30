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
//! `git fetch [--unshallow | --depth <n>]`

extern crate alloc;

use alloc::format;

use nonos_git::{fetch_branch, read_head, Depth, Head};

use crate::command::output::Output;
use crate::term::state::State;

use super::origin::{origin, say_fetch_failure};
use super::repo::{storage, GIT_DIR};

pub(in crate::command::builtin::git) fn run(state: &mut State, argv: &[&[u8]]) {
    let depth = match argv {
        [] => Depth::Keep,
        [b"--unshallow"] => Depth::Full,
        [b"--depth", n] => match core::str::from_utf8(n).ok().and_then(|n| n.parse::<u32>().ok()) {
            Some(n) if n > 0 => Depth::Cut(n),
            _ => {
                Output::new(&mut state.scrollback)
                    .writeln(b"git fetch: --depth takes a number above zero");
                return;
            }
        },
        _ => {
            Output::new(&mut state.scrollback)
                .writeln(b"usage: git fetch [--unshallow | --depth <n>]");
            return;
        }
    };
    let mut s = storage(state);
    let Some(Head::Branch(branch)) = read_head(&s, GIT_DIR) else {
        Output::new(&mut state.scrollback).writeln(b"git fetch: HEAD is not on a branch");
        return;
    };
    let Some(mut transport) = origin(state, &s, "git fetch") else {
        return;
    };
    match fetch_branch(&mut transport, &mut s, GIT_DIR, "origin", &branch, depth) {
        Ok(got) => {
            let tip = got.tip.to_hex();
            let line = format!(
                "origin/{branch} at {} ({} objects, {} new commits) over {}",
                &tip[..12],
                got.objects,
                got.commits,
                transport.route().name()
            );
            Output::new(&mut state.scrollback).writeln(line.as_bytes());
        }
        Err(e) => say_fetch_failure(state, "git fetch", e, transport.refusal()),
    }
}

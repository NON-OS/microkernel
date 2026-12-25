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

//! Rename or move a path. `--` ends the flags, of which mv has none, so a
//! name that looks like one is moved as itself.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_shell::edit::shown::shown;

use super::fs_said::told_words;
use super::{abspath, pid};
use crate::command::flags::{parse, Spec};
use crate::command::output::Output;
use crate::term::state::State;

pub fn mv(state: &mut State, argv: &[&[u8]]) {
    let parsed = match parse(&Spec::new(b"mv", b""), &argv[1..]) {
        Ok(p) => p,
        Err(e) => return Output::new(&mut state.scrollback).writeln(&e),
    };
    let [from, to] = parsed.operands[..] else {
        return Output::new(&mut state.scrollback).writeln(b"usage: mv <src> <dst>");
    };
    let (src, dst) = (abspath(state, from), abspath(state, to));
    let owner = pid(state);
    if let Err(told) = vfs::rename(owner, &src, &dst) {
        let why = told_words(told, vfs::errmsg);
        Output::new(&mut state.scrollback).writeln(&cannot_to(b"mv", b"move", from, to, why));
    }
}

/// `<cmd>: cannot <verb> '<from>' to '<to>': <why>`, as cp and mv say a
/// refusal, each name as typed and as a line shows it.
#[must_use]
pub(super) fn cannot_to(cmd: &[u8], verb: &[u8], from: &[u8], to: &[u8], why: &[u8]) -> Vec<u8> {
    let (from, to) = (shown(from), shown(to));
    let mut line = Vec::with_capacity(cmd.len() + verb.len() + from.len() + to.len() + 24);
    for part in [cmd, b": cannot ", verb, b" '", &from, b"' to '", &to, b"': ", why] {
        line.extend_from_slice(part);
    }
    line
}

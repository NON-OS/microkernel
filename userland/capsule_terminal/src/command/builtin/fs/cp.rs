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

//! Copy a path. A directory needs -r; `--` ends the flags, so a name that
//! looks like one is copied as itself.

use nonos_app_skeleton::clients::vfs;

use super::fs_said::told_words;
use super::mv::cannot_to;
use super::{abspath, pid};
use crate::command::flags::{parse, Spec};
use crate::command::output::Output;
use crate::term::state::State;

pub fn cp(state: &mut State, argv: &[&[u8]]) {
    let parsed = match parse(&Spec::new(b"cp", b"r"), &argv[1..]) {
        Ok(p) => p,
        Err(e) => return Output::new(&mut state.scrollback).writeln(&e),
    };
    let [from, to] = parsed.operands[..] else {
        return Output::new(&mut state.scrollback).writeln(b"usage: cp [-r] <src> <dst>");
    };
    let (src, dst) = (abspath(state, from), abspath(state, to));
    let owner = pid(state);
    if let Err(told) = vfs::copy(owner, &src, &dst, parsed.has(b'r')) {
        let why = told_words(told, vfs::errmsg);
        Output::new(&mut state.scrollback).writeln(&cannot_to(b"cp", b"copy", from, to, why));
    }
}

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

//! Remove files and directories. A directory needs -r; -f swallows errors.

use nonos_app_skeleton::clients::vfs;
use nonos_shell::edit::shown::shown;

use super::fs_said::{cannot, strerror, told_words, ENOENT};
use super::{abspath, pid};
use crate::command::flags::{parse, Spec};
use crate::command::output::Output;
use crate::term::state::State;

pub fn rm(state: &mut State, argv: &[&[u8]]) {
    let parsed = match parse(&Spec::new(b"rm", b"rf"), &argv[1..]) {
        Ok(p) => p,
        Err(e) => return Output::new(&mut state.scrollback).writeln(&e),
    };
    let recursive = parsed.has(b'r');
    let force = parsed.has(b'f');
    if parsed.operands.is_empty() {
        if !force {
            Output::new(&mut state.scrollback).writeln(b"rm: missing path");
        }
        return;
    }
    for arg in parsed.operands {
        let path = abspath(state, arg);
        let owner = pid(state);
        let res = match vfs::lookup(owner, &path) {
            Ok(Some((_, true))) => {
                vfs::rmdir(owner, &path, recursive).map_err(|t| told_words(t, vfs::errmsg))
            }
            Ok(Some((_, false))) => {
                vfs::unlink(owner, &path).map_err(|t| told_words(t, vfs::errmsg))
            }
            Ok(None) => Err(strerror(ENOENT)),
            Err(told) => Err(told_words(told, vfs::errmsg)),
        };
        if let Err(why) = res {
            if !force {
                let line = cannot(b"rm", b"remove", &shown(arg), why);
                Output::new(&mut state.scrollback).writeln(&line);
            }
        }
    }
}

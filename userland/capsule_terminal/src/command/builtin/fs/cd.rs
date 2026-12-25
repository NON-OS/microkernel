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

//! Change the working directory. With no argument, go home: `$HOME`, which
//! every tab starts with as /home/nonos, the directory the vfs seeds.

use nonos_app_skeleton::clients::vfs;
use nonos_shell::edit::shown::shown;

use super::fs_said::{said, strerror, told_words, ENOENT, ENOTDIR};
use super::{abspath, pid};
use crate::command::output::Output;
use crate::term::state::State;

pub fn cd(state: &mut State, argv: &[&[u8]]) {
    let home = crate::term::cwd::home_var(state).to_vec();
    if argv.len() < 2 && home.is_empty() {
        Output::new(&mut state.scrollback).writeln(b"cd: HOME is not set");
        return;
    }
    let target = argv.get(1).copied().unwrap_or(&home);
    let path = abspath(state, target);
    let owner = pid(state);
    if path == b"/" {
        state.cwd.set(path);
        return;
    }
    let why = match vfs::lookup(owner, &path) {
        Ok(Some((_, true))) => return state.cwd.set(path),
        Ok(Some((_, false))) => strerror(ENOTDIR),
        Ok(None) => strerror(ENOENT),
        Err(told) => told_words(told, vfs::errmsg),
    };
    Output::new(&mut state.scrollback).writeln(&said(b"cd", &shown(target), why));
}

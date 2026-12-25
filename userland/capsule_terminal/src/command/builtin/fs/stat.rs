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

//! Show a path's kind, size, write bit and modification time: everything the
//! vfs reports about it. `help stat` promised times; it printed none. The
//! path is printed as a line shows it; a path it cannot read is said in
//! strerror's words.

use nonos_app_skeleton::clients::vfs;
use nonos_shell::edit::shown::shown;

use super::fs_said::{said, strerror, told_words, EIO, ENOENT};
use super::{abspath, pid};
use crate::command::output::Output;
use crate::term::state::State;
use crate::term::util::format_u64;

pub fn stat(state: &mut State, argv: &[&[u8]]) {
    if argv.len() < 2 {
        Output::new(&mut state.scrollback).writeln(b"stat: missing path");
        return;
    }
    let path = abspath(state, argv[1]);
    let owner = pid(state);
    match vfs::stat_full(owner, &path) {
        Ok((size, is_dir, mtime, writable)) => {
            let mut line = alloc::vec::Vec::new();
            line.extend_from_slice(if is_dir { b"dir  " } else { b"file " });
            let mut num = [0u8; 20];
            let n = format_u64(size, &mut num);
            line.extend_from_slice(&num[..n]);
            line.extend_from_slice(if is_dir { b" entries  " } else { b" bytes  " });
            line.extend_from_slice(if writable { b"writable  " } else { b"read-only  " });
            // An mtime of zero is the vfs having no date, said as such.
            if mtime == 0 {
                line.extend_from_slice(b"no modification time  ");
            } else {
                line.extend_from_slice(b"modified ");
                line.extend_from_slice(&super::ls_date::stamp(mtime));
                line.extend_from_slice(b"  ");
            }
            line.extend_from_slice(&shown(&path));
            Output::new(&mut state.scrollback).writeln(&line);
        }
        Err(_) => {
            // stat_full tells no reason; a lookup says whether it is there.
            let why = match vfs::lookup(owner, &path) {
                Ok(None) => strerror(ENOENT),
                Ok(Some(_)) => strerror(EIO),
                Err(told) => told_words(told, vfs::errmsg),
            };
            let line = said(b"stat", &shown(argv[1]), why);
            Output::new(&mut state.scrollback).writeln(&line);
        }
    }
}

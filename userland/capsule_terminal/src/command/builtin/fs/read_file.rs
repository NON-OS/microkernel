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

//! Shared helper: read a file argument into bytes, or report the error.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{self, ReadFailed};
use nonos_shell::edit::shown::shown;

use super::fs_said::{said, strerror, told_words, EIO, ENAMETOOLONG, ENOENT};
use super::{abspath, pid};
use crate::command::output::Output;
use crate::term::state::State;

const MAX_READ: u32 = 256 * 1024;
/// A file past MAX_READ, in strerror's words and with the most it reads.
const TOO_LARGE: &[u8] = b"File too large, more than 256 KiB";

/// The file `arg` names, whole, for the command `cmd`; or None, with the
/// line `cmd: <arg>: <why>` said in the words of the errno, the name as a
/// line shows it.
pub(super) fn slurp(state: &mut State, cmd: &[u8], arg: &[u8]) -> Option<Vec<u8>> {
    let path = abspath(state, arg);
    let owner = pid(state);
    /* One byte past the most, so a longer file is refused, never read cut. */
    let why = match vfs::read_file_why(owner, &path, MAX_READ + 1, 0) {
        Ok(b) if b.len() > MAX_READ as usize => TOO_LARGE,
        Ok(b) => return Some(b),
        Err(ReadFailed::Absent) => strerror(ENOENT),
        Err(ReadFailed::Refused(status)) => strerror(status),
        Err(ReadFailed::Invalid) => strerror(ENAMETOOLONG),
        Err(ReadFailed::Late) => strerror(EIO),
        Err(ReadFailed::Unread(told)) => told_words(told, vfs::errmsg),
    };
    Output::new(&mut state.scrollback).writeln(&said(cmd, &shown(arg), why));
    None
}

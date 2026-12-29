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

//! `/toolchains` is served read only from the tools partition (adr/0024):
//! no op writes a path under it, and no op removes or moves a tree that
//! holds it. Refused before the store is asked, so nothing written to the
//! store can stand where a bundle is mounted later. Pure.

use alloc::string::String;

use super::paths::named;
use crate::protocol::{
    OP_CHMOD, OP_COPY, OP_DIRSTAT, OP_JOURNAL_TOUCH, OP_LIST, OP_MKDIR, OP_OPEN, OP_READLINK,
    OP_RENAME, OP_RMDIR, OP_SETTIMES, OP_STAT, OP_STORE_FORGET, OP_STORE_INSTALL, OP_STORE_PERSIST,
    OP_STORE_REMOVE, OP_STORE_UNINSTALL, OP_SYMLINK, OP_TRUNCATE, OP_UNLINK, O_APPEND, O_CREATE,
    O_TRUNC, O_WRITE,
};
use crate::store::toolchains::under as inside;

/// Whether a request `op` with payload `rest` (past the caller pid) would
/// write under `/toolchains`, or remove or move a tree holding it. A path
/// that does not normalize, or an open whose flags cannot be read, is
/// taken as a write.
pub fn writes(op: u16, rest: &[u8], normalize: impl Fn(&str) -> Option<String>) -> bool {
    let paths = named(op, rest);
    let mut under = [false; 2];
    let mut holds = [false; 2];
    for (i, raw) in paths.iter().enumerate() {
        let Some(raw) = raw else { continue };
        let Some(path) = core::str::from_utf8(raw).ok().and_then(&normalize) else {
            return true;
        };
        under[i] = inside(&path);
        holds[i] = path == "/";
    }
    match op {
        OP_STAT | OP_LIST | OP_DIRSTAT | OP_READLINK => false,
        OP_OPEN => under[0] && open_writes(rest),
        OP_COPY => under[1] || holds[1],
        OP_RMDIR => under[0] || holds[0],
        OP_RENAME => under.iter().chain(&holds).any(|&b| b),
        OP_MKDIR | OP_UNLINK | OP_TRUNCATE | OP_CHMOD | OP_SETTIMES | OP_JOURNAL_TOUCH
        | OP_STORE_PERSIST | OP_STORE_FORGET | OP_STORE_REMOVE | OP_STORE_INSTALL
        | OP_STORE_UNINSTALL | OP_SYMLINK => under[0],
        _ => false,
    }
}

/// Whether an open asks to create, truncate, append or write: the flags
/// word after the path, as open.rs reads it.
pub(super) fn open_writes(rest: &[u8]) -> bool {
    let at = rest.first().map(|&len| 1 + usize::from(len));
    let word = at.and_then(|at| rest.get(at..at + 4)).and_then(|b| b.try_into().ok());
    word.map_or(true, |w| u32::from_le_bytes(w) & (O_CREATE | O_TRUNC | O_APPEND | O_WRITE) != 0)
}

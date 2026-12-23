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

//! The links a request passes through, asked after the gate: no request
//! goes through one, so no handler ever acts on a path a link stands in,
//! and the gate verdict on the path as written is the whole verdict.

use super::fs_gate::named;
use super::handlers::path::normalize;
use crate::protocol::{
    EACCES, EEXIST, ELOOP, OP_COPY, OP_MKDIR, OP_READLINK, OP_RENAME, OP_RMDIR, OP_STAT,
    OP_SYMLINK, OP_UNLINK, REQ_NOFOLLOW,
};
use crate::store::Store;

/// The errno that refuses a request `op` with header `flags` and payload
/// `rest` (past the caller pid) for a link on its way, or None. `caller` is
/// asked, as the handlers ask it, only when the request names a path: the
/// process it acts for, or the errno a payload pid that is not the sender
/// earns, which comes before anything a link would say.
pub fn refusal(
    store: &Store,
    op: u16,
    flags: u16,
    rest: &[u8],
    caller: impl FnOnce() -> Result<u32, i32>,
) -> Option<i32> {
    let paths = named(op, rest);
    if paths.iter().all(Option::is_none) {
        return None;
    }
    let caller = match caller() {
        Ok(pid) => pid,
        Err(errno) => return Some(errno),
    };
    for raw in paths.into_iter().flatten() {
        let Some(path) = core::str::from_utf8(raw).ok().and_then(normalize) else { continue };
        let above = path.match_indices('/').skip(1).map(|(at, _)| &path[..at]);
        if above.into_iter().any(|dir| store.link_at(dir).is_some()) {
            return Some(ELOOP);
        }
        if store.link_at(&path).is_some() {
            if let Some(errno) = at_last(op, flags) {
                return Some(errno);
            }
        }
        // Only its maker moves or looks at a link, so no process can set
        // another one down where its maker will follow it. Removing one
        // redirects nobody, so a link planted in a tree never locks it.
        let foreign = match op {
            OP_RENAME => store.foreign_links(&path, caller),
            OP_STAT => store.link_at(&path).is_some_and(|(_, maker)| maker != caller),
            _ => false,
        };
        if foreign {
            return Some(EACCES);
        }
    }
    None
}

/// What a request `op` meets at a link in its last component: the ops that
/// act on the link itself go on to their handlers; MKDIR finds it taken;
/// every other op would act through it.
fn at_last(op: u16, flags: u16) -> Option<i32> {
    match op {
        OP_UNLINK | OP_RMDIR | OP_RENAME | OP_COPY | OP_SYMLINK | OP_READLINK => None,
        OP_STAT if flags & REQ_NOFOLLOW != 0 => None,
        OP_MKDIR => Some(EEXIST),
        _ => Some(ELOOP),
    }
}

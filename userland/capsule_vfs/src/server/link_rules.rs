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

//! What a link at the last component of a request meets: followed by the
//! ops that name a file or directory, refused to those asked not to follow
//! and to an exclusive create, left to the ops that act on the link itself
//! for a caller that may use it, or look at it.

use crate::protocol::{
    EEXIST, ELOOP, OP_CHMOD, OP_COPY, OP_DIRSTAT, OP_LIST, OP_MKDIR, OP_OPEN, OP_READLINK,
    OP_RENAME, OP_RMDIR, OP_SETTIMES, OP_STAT, OP_SYMLINK, OP_TRUNCATE, OP_UNLINK, O_CREATE,
    O_EXCL, REQ_NOFOLLOW,
};
use crate::store::{OneRoot, Store};

/// Whether `op` acts on what a link at its last component names: the ops
/// that name a file or directory, unless the request asks not to follow.
pub fn follows_last(op: u16, flags: u16) -> bool {
    let named = [OP_OPEN, OP_STAT, OP_LIST, OP_DIRSTAT, OP_CHMOD, OP_TRUNCATE, OP_SETTIMES];
    named.contains(&op) && flags & REQ_NOFOLLOW == 0
}

/// What an op that does not follow meets at a link in its last component:
/// OPEN asked not to follow finds a loop and MKDIR finds the name taken;
/// the ops that act on the link itself, and the stat that asked not to
/// follow, go on to their handlers; the store ops would act through it.
pub fn refuse_at_link(op: u16, flags: u16) -> Result<(), i32> {
    match op {
        OP_MKDIR => Err(EEXIST),
        OP_UNLINK | OP_RMDIR | OP_RENAME | OP_COPY | OP_SYMLINK | OP_READLINK => Ok(()),
        OP_STAT if flags & REQ_NOFOLLOW != 0 => Ok(()),
        _ => Err(ELOOP),
    }
}

/// Whether an OPEN payload (`rest` past the pid) asks for a new file alone.
pub fn excl(rest: &[u8]) -> bool {
    let at = rest.first().map(|&len| 1 + usize::from(len));
    let word = at.and_then(|at| rest.get(at..at + 4)).and_then(|b| b.try_into().ok());
    word.is_some_and(|w| u32::from_le_bytes(w) & (O_CREATE | O_EXCL) == O_CREATE | O_EXCL)
}

/// Whether the link `op` acts on at `to`, or one below it, is refused to
/// `caller` under the one root `root`: a link is moved, replaced or read
/// only by a caller that may use it, so none is set down where another
/// root follows it, and looked at unfollowed by one that may use it or
/// holds its stamp. A removal names nothing, so it is held to no maker.
pub fn refused_use(store: &Store, op: u16, to: &str, caller: u32, root: &OneRoot<'_>) -> bool {
    let at = store.link_at(to);
    match op {
        OP_RENAME => {
            store.foreign_links(to, |stamp, maker| root.get().may_use(stamp, maker, caller))
        }
        OP_READLINK => {
            at.is_some_and(|(_, maker, stamp)| !root.get().may_use(stamp, maker, caller))
        }
        OP_STAT => at.is_some_and(|(_, maker, stamp)| !root.get().may_look(stamp, maker, caller)),
        _ => false,
    }
}

/// Whether `op` meets a link at or below a path it names, not only on its
/// way: a removal, a rename and a copy act on what lies below.
pub fn meets_below(op: u16) -> bool {
    matches!(op, OP_UNLINK | OP_RMDIR | OP_RENAME | OP_COPY)
}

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

//! What each request may reach, by op, decided in one place. Every op the
//! protocol defines is listed here and an op that is not is refused, so an
//! op added to the protocol and the dispatcher is not served until someone
//! says here what it reaches. OP_SEARCH reached the store unchecked because
//! the gate only knew the ops it listed as naming a path (NKA-2026-015).

use crate::protocol::{
    OP_CHMOD, OP_CLOSE, OP_CLOSE_LAST, OP_COPY, OP_DIRSTAT, OP_GENERATION, OP_HEALTHCHECK,
    OP_JOURNAL_LIST, OP_JOURNAL_TOUCH, OP_LIST, OP_LOCK, OP_MKDIR, OP_OPEN, OP_PREAD, OP_PWRITE,
    OP_READ, OP_READLINK, OP_RENAME, OP_RMDIR, OP_SEARCH, OP_SEEK, OP_SETTIMES, OP_STAT,
    OP_STORE_FORGET, OP_STORE_INSTALL, OP_STORE_KEPT, OP_STORE_PERSIST, OP_STORE_REMOVE,
    OP_STORE_STATUS, OP_STORE_UNINSTALL, OP_SYMLINK, OP_TRUNCATE, OP_UNLINK, OP_USAGE, OP_WRITE,
};

/// What a request reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// The paths it names (paths.rs), each asked of the guard. A listing or
    /// a directory total also walks below its path; the store leaves the
    /// guarded trees out of that walk (store/fdtable/shown.rs).
    Named,
    /// The paths it names and everything below them: a copy or removal acts
    /// on a whole subtree, so it is also held off any tree above a guarded
    /// one.
    Subtree,
    /// An open file, by the handle OP_OPEN returned after the gate had
    /// asked about its path.
    Handle,
    /// The store as a whole, naming no path. Its walks leave the guarded
    /// trees out (store/fdtable/shown.rs).
    Whole,
}

/// What `op` reaches, or None for an op the gate does not know, which is
/// refused.
pub fn scope(op: u16) -> Option<Scope> {
    match op {
        OP_OPEN | OP_STAT | OP_LIST | OP_MKDIR | OP_UNLINK | OP_RENAME | OP_TRUNCATE | OP_CHMOD
        | OP_DIRSTAT | OP_STORE_KEPT | OP_STORE_FORGET | OP_STORE_PERSIST | OP_STORE_REMOVE
        | OP_STORE_INSTALL | OP_STORE_UNINSTALL | OP_JOURNAL_TOUCH | OP_SETTIMES | OP_SYMLINK
        | OP_READLINK => Some(Scope::Named),
        OP_COPY | OP_RMDIR => Some(Scope::Subtree),
        OP_CLOSE | OP_CLOSE_LAST | OP_READ | OP_WRITE | OP_PREAD | OP_PWRITE | OP_SEEK
        | OP_LOCK => Some(Scope::Handle),
        OP_HEALTHCHECK | OP_USAGE | OP_STORE_STATUS | OP_JOURNAL_LIST | OP_SEARCH
        | OP_GENERATION => Some(Scope::Whole),
        _ => None,
    }
}

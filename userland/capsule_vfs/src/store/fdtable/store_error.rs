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

//! Why the store refused a request; the handlers answer each with its
//! Linux errno (server/handlers/util.rs).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError {
    NotFound,
    BadFd,
    Full,
    AccessDenied,
    Exists,
    NotEmpty,
    IsDir,
    NotDir,
    Inval,
    /// Held by another handle in a way that conflicts: try again later.
    WouldBlock,
    /// The device behind a read-only tree failed, or refused what it holds.
    Io,
    /// A name longer than the tree it is looked up in can hold.
    NameTooLong,
    /// A write asked of a tree served read only.
    ReadOnly,
    /// The process holds every handle of a read-only tree it may.
    OwnerHandles,
    /// Every handle of a read-only tree is open.
    AllHandles,
    /// A link where links may not stand (links.rs).
    NotPermitted,
}

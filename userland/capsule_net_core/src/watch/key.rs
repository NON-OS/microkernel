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
//! What a watch names: one object this stack holds, and the process that
//! holds it. The owner is part of the key, so a watch can only ever name
//! an object its watcher owns, and a handle number reused by another
//! process is a different key.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Watched {
    /// A TCP connection, by its connection handle.
    Conn { owner: u32, index: u32 },
    /// A TCP listener, by its listener handle.
    Listener { owner: u32, index: u32 },
    /// A bound UDP port.
    Udp { owner: u32, port: u16 },
}

impl Watched {
    /// The process that holds the object.
    pub fn owner(&self) -> u32 {
        match *self {
            Watched::Conn { owner, .. }
            | Watched::Listener { owner, .. }
            | Watched::Udp { owner, .. } => owner,
        }
    }
}

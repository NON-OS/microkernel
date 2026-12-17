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

//! The word of the tool form of `MkProcSpawn` that takes no console grant
//! (ADR 0006, the children page): the child is held to the caps it asks less
//! FileSystem, so at most CoreExec, IPC and Memory, whatever
//! grants a person gave its image. It only narrows. Pure: read by
//! syscall/microkernel/proc_spawn/tool.rs and from_vfs/load/tool_child.rs.

use super::rules::FILE_SYSTEM;

/// The caps a tool start asks: with the word, those asked less FileSystem.
#[must_use]
pub fn asked(no_grant: bool, requested: u64) -> u64 {
    if no_grant {
        requested & !FILE_SYSTEM
    } else {
        requested
    }
}

/// The console grants of the image a tool start takes: none with the word.
#[must_use]
pub fn taken(no_grant: bool, grants: u64) -> u64 {
    if no_grant {
        0
    } else {
        grants
    }
}

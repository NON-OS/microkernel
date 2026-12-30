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
//! What can be wrong with a frame, and the errno each answer carries.

/// The errnos the engine answers with, as abi/syscalls.toml numbers them.
pub mod errno {
    pub const ENOENT: i32 = -2;
    /// A handle or session an engine.tide gave before it ended: the
    /// engine that answers now never takes it for one of its own.
    pub const ESRCH: i32 = -3;
    pub const EIO: i32 = -5;
    pub const E2BIG: i32 = -7;
    pub const ENOMEM: i32 = -12;
    pub const EACCES: i32 = -13;
    pub const EBUSY: i32 = -16;
    pub const EINVAL: i32 = -22;
    pub const ERANGE: i32 = -34;
    pub const ENOSYS: i32 = -38;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireError {
    /// The bytes end before the frame, a body or a token array does.
    Short,
    /// Bytes remain after everything the counts announce.
    Trailing,
    BadMagic,
    BadVersion,
    /// A field holds a value its type does not define.
    BadValue,
    UnknownOp,
    /// The message does not fit in the buffer of the caller or in one frame.
    TooBig,
}

impl WireError {
    pub fn errno(self) -> i32 {
        match self {
            WireError::UnknownOp => errno::ENOSYS,
            WireError::TooBig => errno::E2BIG,
            _ => errno::EINVAL,
        }
    }
}

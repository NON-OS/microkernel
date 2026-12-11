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

//! What a mount answers with: its errors, a seek origin, a stat, and its
//! limits on open handles.

use crate::error::Error;

/// Handles open at once, and the most one process holds.
pub const HANDLES: usize = 256;
pub const PER_OWNER: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MountError {
    NotFound,
    IsDir,
    BadHandle,
    Full,
    Invalid,
    /// The drive refused a read: a chunk those of not its digest, or the device.
    Drive(Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whence {
    Set,
    Cur,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stat {
    pub size: u64,
    pub is_dir: bool,
    pub mode: u16,
}

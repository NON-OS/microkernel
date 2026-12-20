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

//! What a foreign volume read can come to besides its bytes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsError {
    /// The sector source refused a read.
    Device,
    /// The volume is not of the kind asked for.
    NotThisFs,
    /// A structure on the volume does not add up; the name says which.
    Corrupt(&'static str),
    /// A feature of the volume this reader does not follow; the name says which.
    Unsupported(&'static str),
    NotFound,
    NotDir,
    IsDir,
}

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

//! What a foreign volume read or write can come to besides its bytes, and
//! the sentence a person is shown for each: a refusal names the feature, so
//! the owner of the drive learns why it was not opened.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsError {
    /// The sector source refused a read.
    Device,
    /// The volume is not of the kind asked for.
    NotThisFs,
    /// A structure on the volume does not add up; the name says which.
    Corrupt(&'static str),
    /// A volume feature or file layout refused by name rather than read
    /// wrong (a compressed stream, a block-mapped file); the caller can say
    /// which to the person who brought the drive.
    Refused(&'static str),
    /// No room left for what was asked: clusters, or entries in a fixed root.
    NoSpace,
    /// A name the volume cannot hold, or one already taken.
    BadName,
    Exists,
    /// A directory that still holds entries.
    NotEmpty,
    NotFound,
    NotDir,
    IsDir,
}

impl core::fmt::Display for FsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            FsError::Device => f.write_str("the drive did not answer a read or a write"),
            FsError::NotThisFs => f.write_str("the drive does not hold this kind of volume"),
            FsError::Corrupt(what) => write!(f, "the volume is damaged: {what} does not add up"),
            FsError::Refused(what) => {
                write!(f, "this drive holds {what}, which NONOS leaves alone rather than risk it")
            }
            FsError::NoSpace => f.write_str("the drive has no room left for this"),
            FsError::BadName => f.write_str("this drive cannot keep a name like that"),
            FsError::Exists => f.write_str("something on the drive already has that name"),
            FsError::NotEmpty => f.write_str("the folder still holds files"),
            FsError::NotFound => f.write_str("nothing on the drive has that name"),
            FsError::NotDir => f.write_str("that is a file, not a folder"),
            FsError::IsDir => f.write_str("that is a folder, not a file"),
        }
    }
}

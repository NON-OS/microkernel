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

/// How an OPEN request asks for its file: the flags of the request, as
/// handlers/open.rs decodes them, in the order the wire gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenMode {
    /// Make the file when it is not there.
    pub create: bool,
    /// Refuse a file that is already there.
    pub exclusive: bool,
    /// Empty the file.
    pub truncate: bool,
    /// Every write goes to the end.
    pub append: bool,
    /// The handle may write.
    pub writable: bool,
    /// The caller means to write (O_WRITE): a file without its write bit is
    /// refused at the open, not at the first write.
    pub demand: bool,
}

impl OpenMode {
    /// Read an existing file.
    pub const READ: OpenMode = OpenMode::new(false, false, false, false, false);
    /// Read and write an existing file.
    pub const WRITE: OpenMode = OpenMode::new(false, false, false, false, true);
    /// Write an existing file from its start, emptied.
    pub const TRUNCATE: OpenMode = OpenMode::new(false, false, true, false, true);
    /// Write an existing file at its end.
    pub const APPEND: OpenMode = OpenMode::new(false, false, false, true, true);
    /// Write a file, made when it is not there.
    pub const CREATE: OpenMode = OpenMode::new(true, false, false, false, true);
    /// Write a file emptied, made when it is not there.
    pub const REPLACE: OpenMode = OpenMode::new(true, false, true, false, true);
    /// Write a new file, refused when the name is taken.
    pub const CREATE_NEW: OpenMode = OpenMode::new(true, true, false, false, true);

    pub const fn new(
        create: bool,
        exclusive: bool,
        truncate: bool,
        append: bool,
        writable: bool,
    ) -> Self {
        OpenMode { create, exclusive, truncate, append, writable, demand: false }
    }

    /// The same, from a caller that means to write.
    pub const fn demanding(self) -> Self {
        OpenMode { demand: true, ..self }
    }
}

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

//! What goes on the drive: each path and what it is.

use std::path::PathBuf;

/// Where the bytes of a file come from while the image is written.
#[derive(Clone, Debug)]
pub enum Source {
    Bytes(Vec<u8>),
    /// A file on the host, read as the image is written; its length must
    /// still be `size` then, or the pack fails.
    Path(PathBuf, u64),
}

impl Source {
    pub fn size(&self) -> u64 {
        match self {
            Source::Bytes(b) => b.len() as u64,
            Source::Path(_, n) => *n,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Item {
    File { source: Source, mode: u16, sha256: Option<[u8; 32]> },
    Dir { mode: u16 },
    Link { target: Vec<u8> },
}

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

//! One entry of the table: a file, a directory or a symbolic link.
//!
//! ```text
//!   0 path_off  4 path_len  8 link_off  12 link_len   (into the pool)
//!   16 kind  17 flags  18 mode  20 zero
//!   24 offset (into the data)  32 size  40 sha256
//! ```

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File = 1,
    Dir = 2,
    Link = 3,
}

/// Flag: the entry carries the SHA-256 its catalogue pins.
pub const HAS_SHA256: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'t> {
    /// Its path from the root of the drive: no leading '/', no '.' or '..'.
    pub path: &'t [u8],
    pub kind: Kind,
    /// The permission bits, 0o7777 at most.
    pub mode: u16,
    /// The bytes of a file: from `offset` into the data, `size` of them.
    pub offset: u64,
    pub size: u64,
    /// The target of a link, as readlink gives it.
    pub link: &'t [u8],
    /// The SHA-256 a catalogue pins, so a model is opened by it.
    pub sha256: Option<[u8; 32]>,
}

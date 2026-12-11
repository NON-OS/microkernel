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

//! The nodes of the trees the personality makes (made/synth). The number
//! as text is mounted as it ships (roots.rs); `Node` is that of node.rs, less
//! its device variant, since that file also resolves every /dev, /proc and
//! /sys path, which needs the whole tree mounted.

#[path = "../../../../../capsule_linux/src/linux/file/made/synth/roots.rs"]
mod roots;

pub use roots::{num, ROOTS};

/// What a path in a made tree is.
pub enum Node {
    /// A directory and the names in it.
    Dir(Vec<Vec<u8>>),
    /// A file whose bytes are made at each read, and its permission bits.
    Text(u32),
    /// A symbolic link, as readlink gives it.
    Link(Vec<u8>),
    /// There, and refused on purpose: the reason is said when it is opened.
    Refused(&'static str),
}

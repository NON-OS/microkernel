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

//! ext4: the superblock and group descriptors, inodes, extent trees,
//! directories, and file bytes, read and written. The legacy block map of
//! ext2 and ext3, inline data and indexed directories are not written; a
//! volume or file that needs them is refused by name.

mod crc;
mod csum;
mod dir;
mod extent;
mod file;
mod inode;
mod super_block;
mod volume;
mod write;

pub use dir::Entry;
pub use super_block::Geometry;
pub use volume::Ext4;

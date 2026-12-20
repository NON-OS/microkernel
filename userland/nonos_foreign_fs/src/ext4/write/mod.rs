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

//! Writing an ext4 volume without its journal: a file written whole, a
//! directory made, a name removed, in the order a cut can stand: the new
//! blocks and the bitmaps that claim them, the inode, the name that points
//! at it, then the old blocks freed and the superblock totals last. A cut
//! leaves the old file or the new one, at worst with blocks or an inode
//! claimed that no name reaches, which e2fsck gives back.

mod bitmap;
mod blocks;
mod dirent;
mod dirs;
mod fresh;
mod inodes;
mod meta;
mod node;
mod ops;
mod steps;
mod tail;
mod tree;
mod unlink;

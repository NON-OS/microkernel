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

//! FAT12, FAT16 and FAT32: the boot sector, the allocation table,
//! directories with their long names, and file bytes, read and written.

mod boot;
mod chain;
mod check;
mod dir;
mod dirent;
mod name;
mod path;
mod table;
mod volume;
mod write;

pub use boot::{Geometry, Root, Width};
pub use dirent::Entry;
pub use volume::Fat;

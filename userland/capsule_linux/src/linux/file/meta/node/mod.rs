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

//! One source for stat, lstat, fstat, fstatat and statx metadata.

/*
 * What stat says about a path or a descriptor, from one place, so stat,
 * lstat, fstat, fstatat and statx never disagree.
 */

mod device;
mod fd;
mod made;
mod path;

pub use super::statbuf::Meta;
pub use fd::{now, of_fd};
pub use path::of;

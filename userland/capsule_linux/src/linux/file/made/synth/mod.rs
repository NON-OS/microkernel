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

//! Made files under /dev, /proc and /sys, built again at every read.

/*
 * The files NONOS makes rather than keeps: /dev, /proc and /sys.
 *
 * None of them is in the store. Each is answered from the declared surface
 * (`declared`), from the view of the family (`view`), or from the asking guest
 * itself, and is made again at every read, so a descriptor carried through
 * dup or fork reads what is true when it reads, as on Linux.
 */

mod node;
mod refused_write;
mod roots;

pub use node::{node, owns, Node, S_IFCHR, S_IFDIR, S_IFLNK, S_IFREG};
pub use refused_write::refused_write;
pub use roots::{num, ROOTS};

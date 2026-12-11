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

//! The getxattr, setxattr, listxattr and removexattr families over the table of the family.

/*
 * The xattr calls: get, set, list and remove, by path (following the last
 * link or not) and by descriptor, on the table of the family (xattrs/xattr_table/).
 */

mod answer;
mod calls;
mod give;

pub use calls::{by_fd, by_path, Args, Op};

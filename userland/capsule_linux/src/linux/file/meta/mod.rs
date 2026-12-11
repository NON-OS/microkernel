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

//! File metadata calls: stat, statx, statfs, access, readlink and chmod.

/* What the store knows about a name, and what a program may do with it. */

mod exec_target;
mod node;
mod perms;
mod perms_at2;
mod perms_target;
mod query;
pub(super) mod stat;
mod statbuf;
mod statfs;
mod statx;

pub use exec_target::exec_target;
pub use node::{now as now_ms, of as meta_of};
pub use perms::{chmod, fchmod, fchmodat};
pub use perms_at2::fchmodat2;
pub use query::{access, faccessat, is_link, readlinkat};
pub use stat::{fstat, look, newfstatat};
pub use statfs::{fstatfs, statfs};
pub use statx::statx;

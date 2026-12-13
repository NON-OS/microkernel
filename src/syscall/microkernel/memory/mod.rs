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

//! The memory syscalls: `sys_mmap`, `sys_munmap`, their constants, the user
//! virtual address allocator and per-process mmap accounting.

mod accounting;
mod consts;
mod mmap;
mod munmap;
mod page_bits;
mod perms;
mod va;

pub use accounting::dump_mmap_accounting;
pub use mmap::sys_mmap;
pub use munmap::sys_munmap;

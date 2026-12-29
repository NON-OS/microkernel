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

//! The memory syscalls: `sys_mmap`, `sys_mprotect`, `sys_munmap`, their
//! constants and rules, the lock of an address space, the user virtual
//! address allocator and per-process mmap accounting.

mod accounting;
mod consts;
mod frame_share;
mod mmap;
mod mprotect;
mod munmap;
mod page_bits;
mod perms;
mod protect_chunks;
mod protect_leaves;
mod protect_range;
mod protect_rule;
mod protect_view;
mod space_claims;
mod space_lock;
mod va;

pub use accounting::dump_mmap_accounting;
pub(crate) use accounting::program_ended as forget_unmaps;
pub use frame_share::forget as forget_frame_share;
pub use mmap::sys_mmap;
pub use mprotect::sys_mprotect;
pub use munmap::sys_munmap;

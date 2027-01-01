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

//! The calls that shape the address space of a guest: `mmap`, `munmap`, `brk`,
//! `mprotect` and `mremap`, and the ones that ask about it or lock it.

mod advise;
mod advise_drop;
mod lock;
mod map;
mod map_anon;
mod map_args;
pub(crate) mod map_exec;
pub(crate) mod map_exec_held;
mod map_exec_windows;
mod map_file;
mod map_fill;
mod map_free;
mod map_kind;
mod map_memfd;
mod map_place;
mod map_refused;
mod map_req;
mod map_reuse;
mod map_reuse_table;
mod map_shared;
mod map_whole;
mod memory;
mod numa;
mod numa_move;
mod numa_pages;
mod pkey;
mod prot;
mod prot_args;
mod prot_span;
mod prot_unpinned;
mod prot_walk;
mod remap;
mod remap_args;
mod remap_move;
mod remap_one;
mod remote;
mod remote_rule;
mod resident;
mod sync;

pub use advise::madvise;
pub use lock::{mlock, mlock2, mlockall};
pub use map::mmap;
pub use map_req::MapReq;
pub use map_reuse::forget as forget_freed;
pub use memory::{brk, munmap};
pub use numa::{get_mempolicy, set_mempolicy};
pub use numa_move::{migrate_pages, set_mempolicy_home_node};
pub use numa_pages::move_pages;
pub use pkey::{pkey_alloc, pkey_free, pkey_refusal};
pub use prot::mprotect;
pub use remap::mremap;
pub use remote::process_madvise;
pub use resident::mincore;
pub use sync::msync;

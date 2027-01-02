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

//! mmap, mprotect, mremap and munmap: what each refuses from its arguments;
//! the NUMA policy a guest is told; and the address space a guest gave
//! back, offered again and forgotten when the process ends; and where a
//! mapping goes.

#[path = "../../../../../capsule_linux/src/linux/call/mem/map_args/mod.rs"]
pub mod map_args;
#[path = "../../../../../capsule_linux/src/linux/call/mem/map_free.rs"]
pub mod map_free;
#[path = "../../../../../capsule_linux/src/linux/call/mem/map_place.rs"]
pub mod map_place;
#[cfg(test)]
mod map_place_tests;
#[path = "../../../../../capsule_linux/src/linux/call/mem/map_req.rs"]
pub mod map_req;
#[path = "../../../../../capsule_linux/src/linux/call/mem/map_reuse.rs"]
pub mod map_reuse;
#[path = "../../../../../capsule_linux/src/linux/call/mem/map_reuse_table.rs"]
pub mod map_reuse_table;
#[cfg(test)]
mod map_reuse_tests;
#[path = "../../../../../capsule_linux/src/linux/call/mem/numa.rs"]
pub mod numa;
#[path = "../../../../../capsule_linux/src/linux/call/mem/numa_move.rs"]
pub mod numa_move;
#[cfg(test)]
mod numa_move_tests;
#[path = "../../../../../capsule_linux/src/linux/call/mem/numa_pages.rs"]
pub mod numa_pages;
#[cfg(test)]
mod numa_pages_tests;
#[cfg(test)]
mod numa_tests;
#[path = "../../../../../capsule_linux/src/linux/call/mem/pkey.rs"]
pub mod pkey;
#[cfg(test)]
mod pkey_tests;
#[path = "../../../../../capsule_linux/src/linux/call/mem/prot_args.rs"]
pub mod prot_args;
#[path = "../../../../../capsule_linux/src/linux/call/mem/prot_unpinned.rs"]
pub mod prot_unpinned;
#[path = "../../../../../capsule_linux/src/linux/call/mem/remap_args.rs"]
pub mod remap_args;

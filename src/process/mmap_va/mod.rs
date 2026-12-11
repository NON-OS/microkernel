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

//! Per-process VA allocator for `MkMmap`. A bump cursor between
//! [`USER_MMAP_BASE`] and [`USER_MMAP_END`] gives fresh ranges; a
//! sorted free list reclaims released ranges and coalesces
//! neighbours so a long-running capsule that mmaps and munmaps
//! does not fragment its address space.
//!
//! A caller-supplied (`addr != 0`) mapping inside the allocator window
//! takes its exact range through [`MmapVa::reserve_at`], under the same lock
//! as [`MmapVa::reserve`], so a fixed mapping and an allocator-chosen one in
//! another thread of the process can never be handed the same pages.
//!
//! A guarded range (`reserve_guarded`) comes with a page before and a page
//! after that the allocator keeps and nobody maps, so a mapping of another
//! the frames of the process (a surface view) is never adjacent to anything else in
//! this address space: an overrun from either side faults. Plain ranges stay
//! unguarded, because the heap maps itself in pieces that must meet end to
//! end (libc heap/span.rs).

extern crate alloc;

mod free_list;
mod guards;
mod release;
mod reserve;
mod types;

// The two device windows of the broker, by path from this file, so the kernel,
// its host proofs and the extraction crate all read the one definition.
// Public as the test of the broker is (hardware::broker::touches_device_window);
// the allocator reads the bounds.
#[path = "../../hardware/broker/windows.rs"]
pub mod windows;

pub use types::MmapVa;

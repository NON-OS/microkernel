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

//! The pure part of the guest of the capsule: page arithmetic and the layout of a
//! the address space of the guest, re-exported under the names the capsule
//! `guest` module gives them.

#[path = "../../../../capsule_linux/src/linux/guest/blocked.rs"]
mod blocked;
#[path = "../../../../capsule_linux/src/linux/guest/fd_kind.rs"]
pub mod fd_kind;
#[path = "../../../../capsule_linux/src/linux/guest/futex_pick.rs"]
pub mod futex_pick;
#[path = "../../../../capsule_linux/src/linux/guest/held.rs"]
pub mod held;
/* The guest a mounted call is handed: memory, descriptors and links. */
mod host_guest;
/* Where threads/futex.rs looks for the guest it adds to. */
use host_guest as handle;
/* A span of the address space, as /proc reads it. */
mod host_region;
/* Where held.rs and region_cut.rs look for the span. */
use host_region as region;
#[path = "../../../../capsule_linux/src/linux/guest/layout.rs"]
pub mod layout;
#[path = "../../../../capsule_linux/src/linux/guest/links.rs"]
pub mod links;
#[path = "../../../../capsule_linux/src/linux/guest/links_add.rs"]
pub mod links_add;
#[path = "../../../../capsule_linux/src/linux/guest/links_box.rs"]
pub mod links_box;
#[path = "../../../../capsule_linux/src/linux/guest/links_load.rs"]
pub mod links_load;
/* The box paths of the running packages, as a test holds them (links_own.rs). */
pub mod links_own;
#[path = "../../../../capsule_linux/src/linux/guest/links_room.rs"]
pub mod links_room;
#[path = "../../../../capsule_linux/src/linux/guest/mem.rs"]
pub mod mem;
#[path = "../../../../capsule_linux/src/linux/guest/mem_code.rs"]
pub mod mem_code;
#[path = "../../../../capsule_linux/src/linux/guest/memory.rs"]
pub mod memory;
#[path = "../../../../capsule_linux/src/linux/guest/region_cut.rs"]
pub mod region_cut;
#[path = "../../../../capsule_linux/src/linux/guest/region_find.rs"]
mod region_find;
#[path = "../../../../capsule_linux/src/linux/guest/sigalt/mod.rs"]
pub mod sigalt;
#[path = "../../../../capsule_linux/src/linux/guest/sigrestart.rs"]
pub mod sigrestart;
#[path = "../../../../capsule_linux/src/linux/guest/sigstate.rs"]
pub mod sigstate;
#[path = "../../../../capsule_linux/src/linux/guest/slots.rs"]
pub mod slots;
/* The futex waiters' wake, requeue and end, as they ship. */
mod threads;
#[path = "../../../../capsule_linux/src/linux/guest/timer.rs"]
pub mod timer;
#[path = "../../../../capsule_linux/src/linux/guest/watch.rs"]
pub mod watch;
#[path = "../../../../capsule_linux/src/linux/guest/windows.rs"]
pub mod windows;

pub use blocked::Blocked;
pub use fd_kind::Kind;
pub use host_guest::{Fd, Guest};
pub use host_region::Region;
pub use layout::{
    BRK_BASE, EXEC_BASE, INTERP_BASE, MMAP_BASE, MMAP_LIMIT, STACK_SIZE, STACK_TOP, USER_MAX,
};
pub use links::Links;
pub use mem::{
    at_offset, maps_full, page_down, page_len, page_up, span_within, MAX_MAPS, MAX_SPAN, PAGE,
};
pub use watch::{EPOLLET, EPOLLONESHOT};
pub use windows::window_met;

#[cfg(test)]
mod links_box_tests;
#[cfg(test)]
mod links_follow_tests;

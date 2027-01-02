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

//! A hosted process: what it is, what it has open, and how this capsule
//! reaches into it.

mod blocked;
mod event;
mod exports;
mod fd;
mod fd_dup;
mod fd_empty;
mod fd_kind;
mod fd_make;
mod fork_state;
pub mod futex_pick;
mod handle;
mod handle_new;
mod held;
mod held_pages;
mod layout;
mod links;
mod links_add;
pub(crate) mod links_box;
mod links_list;
mod links_load;
mod links_own;
mod links_room;
mod mem;
mod mem_charge;
mod mem_code;
mod mem_commit;
mod mem_copy;
mod mem_like;
mod mem_map;
mod mem_reserve;
pub mod mem_rows;
mod mem_span;
mod mem_unmap;
pub mod memfd_spans;
pub mod memory;
mod region;
mod region_cut;
mod region_find;
mod region_mark;
mod region_prot;
pub mod sigalt;
pub mod sigdefault;
pub mod siginfo;
mod siglive;
pub mod sigpark;
pub mod sigqueue;
mod sigqueue_new;
mod sigqueue_ops;
mod sigraise;
pub mod sigrestart;
pub mod sigstate;
mod sigtake;
pub mod sigthread;
mod sigthread_copy;
pub mod sigtimer;
mod sigtimer_rearm;
pub mod sigwaits;
mod sigwake;
pub mod slots;
mod threads;
mod timer;
mod watch;
mod windows;

pub use exports::*;

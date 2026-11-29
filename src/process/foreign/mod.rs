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

//! Hosting code the kernel does not trust and does not understand.

mod clear;
mod enrol;
mod exec;
mod exec_context;
mod exec_enter;
mod exec_swap;
mod fork;
mod frame;
mod frame_cpu;
mod frame_snapshot;
mod guest_name;
mod guest_stats;
mod interrupt;
mod lazy;
mod notice;
mod peer_chunk;
mod peer_copy;
mod peer_fill;
mod peer_guard;
mod peer_lock;
mod peer_map;
mod peer_pin;
mod peer_prot;
mod peer_protect;
mod peer_rows;
mod peer_rows_shape;
mod peer_tls;
mod peer_unmap;
mod registry;
mod resume;
mod room;
pub(crate) mod seal;
mod signal_call;
mod signal_enter;
mod signal_fpu;
mod signal_regs;
mod spawn;
mod spawn_guest;
mod spawn_start;
mod start_context;
mod thread;
mod trap;
mod trap_claim;
mod trap_frame;
mod trap_reply;
mod trap_table;
mod trap_wait;
mod wait;

pub use clear::clear;
pub use exec::sys_foreign_exec;
pub use fork::sys_foreign_fork;
pub use frame::ForeignFrame;
pub use frame_snapshot::FRAME_WORDS;
pub use interrupt::{on_user_tick, sys_foreign_interrupt, TICK_FRAME_WORDS};
pub use lazy::fault as lazy_fault;
pub use notice::note_signal_death;
pub use peer_lock::without_peer_calls;
pub use peer_map::sys_peer_map;
pub use peer_pin::{sys_peer_pin, sys_peer_unpin};
pub use peer_protect::sys_peer_protect;
pub use peer_rows::sys_peer_read_rows;
pub use registry::{is_foreign, supervisor_of};
pub use signal_call::{sys_foreign_context, sys_foreign_signal};
pub use spawn::sys_foreign_spawn;
pub use spawn_start::sys_foreign_start;
pub use thread::sys_foreign_thread;
pub use trap::redirect;
pub use trap_reply::sys_foreign_reply;
pub use wait::sys_foreign_wait;
pub use {peer_copy::sys_peer_copy, peer_fill::fill_guest};
pub use {peer_tls::sys_peer_tls, peer_unmap::sys_peer_unmap};

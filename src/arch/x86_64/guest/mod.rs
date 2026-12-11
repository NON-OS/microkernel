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

//! The registers of a hosted guest on x86_64: the frame syscall.S pushes, the
//! user stack pointer the entry saved, and Linux `struct sigcontext`
//! order for the words a supervisor reads and writes.

mod fields;
mod fpu;
mod frame_cpu;
mod frame_snapshot;
mod signal_regs;
mod start;
mod tick_frame;

pub use fields::{enter_call, set_pc, set_return, set_sp};
pub use fpu::{
    fpu_blank, fpu_clean, fpu_give_back, fpu_keep, fpu_keep_into, fpu_put, GuestFpu, HeldFpu,
};
pub use frame_snapshot::{capture, resume_pc, EntryFrame, FRAME_WORDS};
pub use signal_regs::{from_words, to_words, WORDS};
pub use start::{fresh, resume, sane};
pub use tick_frame::{tick_enter, tick_hold, TickFpu, TickFrame, WORDS as TICK_WORDS};

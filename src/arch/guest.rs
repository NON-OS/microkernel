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

//! The register file of a hosted guest (process::foreign) as this
//! architecture keeps it: what a trapped syscall leaves on the kernel stack,
//! the words a supervisor reads and writes for a parked guest, the frame a
//! timer tick saves when it stops a guest, and where the guest resumes. x86_64 and aarch64 each give one, and process::foreign
//! hosts guests on both; riscv64 has no guest hosting (foreign_absent.rs).

#[cfg(target_arch = "x86_64")]
pub use super::x86_64::guest::{
    capture, enter_call, fpu_blank, fpu_clean, fpu_give_back, fpu_keep, fpu_keep_into, fpu_put,
    fresh, from_words, resume, resume_pc, sane, set_pc, set_return, set_sp, tick_enter, tick_hold,
    to_words, EntryFrame, GuestFpu, HeldFpu, TickFpu, TickFrame, FRAME_WORDS, TICK_WORDS, WORDS,
};

#[cfg(target_arch = "aarch64")]
pub use super::aarch64::guest::{
    capture, enter_call, fpu_blank, fpu_clean, fpu_give_back, fpu_keep, fpu_keep_into, fpu_put,
    fresh, from_words, resume, resume_pc, sane, set_pc, set_return, set_sp, tick_enter, tick_hold,
    to_words, EntryFrame, GuestFpu, HeldFpu, TickFpu, TickFrame, WORDS,
};

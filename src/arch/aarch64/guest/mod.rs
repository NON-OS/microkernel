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

//! The registers of a hosted guest on aarch64: what an `svc` from EL0 leaves in
//! the exception frame, the words a supervisor reads and writes for a parked
//! guest in the arm64 of Linux `struct sigcontext` order, and the way back to
//! EL0. The thread pointer, tpidr_el0, is not in the register file: the
//! control block keeps it, and `resume` installs it.

use crate::arch::aarch64::context::SavedUser;

mod capture;
mod regs;
mod resume;
mod tick;

pub use crate::arch::aarch64::fpu::guest::{clean as fpu_clean, keep as fpu_keep, put as fpu_put};
/// A redirected thread FP, SIMD and SME state, TPIDR2_EL0 with it.
pub use crate::arch::aarch64::fpu::held::{
    blank as fpu_blank, give_back as fpu_give_back, keep_into as fpu_keep_into, HeldFpu,
};
/// The state kept: the FP/SIMD registers, FPSR and FPCR.
pub use crate::arch::aarch64::fpu::FpSimdContext as GuestFpu;
pub use capture::{capture, EntryFrame};
pub use regs::{
    enter_call, fresh, from_words, resume_pc, sane, set_pc, set_return, set_sp, to_words, WORDS,
};
pub use resume::resume;
pub use tick::{tick_enter, tick_hold, TickFpu, TickFrame};

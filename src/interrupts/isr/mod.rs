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

//! The interrupt service routine entry points: the assembly trampolines per
//! vector, the timer trampoline, and the wrappers, with fatal ones for
//! double fault and machine check.

mod timer_trampoline;
mod trampolines;
mod wrappers;
mod wrappers_fatal;

pub use trampolines::{
    ac_trampoline, bp_trampoline, br_trampoline, db_trampoline, de_trampoline, gpf_trampoline,
    int80_trampoline, keyboard_trampoline, mf_trampoline, mouse_trampoline, nm_trampoline,
    np_trampoline, of_trampoline, page_fault_trampoline, ss_trampoline, timer_trampoline,
    ts_trampoline, ud_trampoline, ve_trampoline, xf_trampoline,
};
pub use wrappers::{
    isr_alignment_check, isr_bound_range, isr_breakpoint, isr_debug, isr_divide_error,
    isr_invalid_opcode, isr_nmi, isr_overflow, isr_page_fault, isr_simd_fp,
};
pub use wrappers_fatal::{isr_double_fault, isr_machine_check};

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

//! Plain `extern "x86-interrupt"` entries. Only NMI is installed from here
//! (#DF and #MC are in `wrappers_fatal`); the rest duplicate trampolined
//! vectors.

use x86_64::structures::idt::{InterruptStackFrame, PageFaultErrorCode};

use crate::interrupts::handlers;

pub extern "x86-interrupt" fn isr_divide_error(frame: InterruptStackFrame) {
    handlers::divide_error(frame);
}

pub extern "x86-interrupt" fn isr_debug(frame: InterruptStackFrame) {
    handlers::debug(frame);
}

pub extern "x86-interrupt" fn isr_nmi(frame: InterruptStackFrame) {
    // An NMI can land in ring 3 with AC set; see `entry_flags`. From ring 3
    // it also takes the entry speculation work.
    crate::arch::interrupt::clear_ac();
    crate::security::hardening::speculation::gate_entry(frame.code_segment);
    handlers::nmi(frame);
}

pub extern "x86-interrupt" fn isr_breakpoint(frame: InterruptStackFrame) {
    handlers::breakpoint(frame);
}

pub extern "x86-interrupt" fn isr_overflow(frame: InterruptStackFrame) {
    handlers::overflow(frame);
}

pub extern "x86-interrupt" fn isr_bound_range(frame: InterruptStackFrame) {
    handlers::bound_range_exceeded(frame);
}

pub extern "x86-interrupt" fn isr_invalid_opcode(frame: InterruptStackFrame) {
    handlers::invalid_opcode(frame);
}

pub extern "x86-interrupt" fn isr_page_fault(frame: InterruptStackFrame, code: PageFaultErrorCode) {
    handlers::page_fault(frame, code.bits());
}

pub extern "x86-interrupt" fn isr_alignment_check(frame: InterruptStackFrame, _error_code: u64) {
    handlers::alignment_check(frame);
}

pub extern "x86-interrupt" fn isr_simd_fp(frame: InterruptStackFrame) {
    handlers::simd_floating_point(frame);
}

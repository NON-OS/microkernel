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

//! The IPI gate functions `install` puts in the IDT. Each clears AC first:
//! an IPI can land while ring 3 runs with it set, and with AC set SMAP does
//! not fault. Taken from ring 3, each then runs the entry speculation work
//! before the handler.

use x86_64::structures::idt::InterruptStackFrame;

use super::super::handlers;
use crate::arch::interrupt::clear_ac;

pub(super) extern "x86-interrupt" fn tlb_shootdown(frame: InterruptStackFrame) {
    clear_ac();
    crate::security::hardening::speculation::gate_entry(frame.code_segment);
    handlers::tlb_shootdown();
}

pub(super) extern "x86-interrupt" fn reschedule(frame: InterruptStackFrame) {
    clear_ac();
    crate::security::hardening::speculation::gate_entry(frame.code_segment);
    handlers::reschedule();
}

pub(super) extern "x86-interrupt" fn call_function(frame: InterruptStackFrame) {
    clear_ac();
    crate::security::hardening::speculation::gate_entry(frame.code_segment);
    handlers::call_function();
}

pub(super) extern "x86-interrupt" fn barrier(frame: InterruptStackFrame) {
    clear_ac();
    crate::security::hardening::speculation::gate_entry(frame.code_segment);
    handlers::barrier();
}

// These two never return, but an interrupt gate takes a handler typed as
// returning unit, so the divergence stays inside the call rather than in the
// signature.
pub(super) extern "x86-interrupt" fn panic(frame: InterruptStackFrame) {
    clear_ac();
    crate::security::hardening::speculation::gate_entry(frame.code_segment);
    handlers::panic()
}

pub(super) extern "x86-interrupt" fn stop(frame: InterruptStackFrame) {
    clear_ac();
    crate::security::hardening::speculation::gate_entry(frame.code_segment);
    handlers::stop()
}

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

//! The body every broker entry shares, as a macro so each vector gets its
//! own `extern "x86-interrupt"` function with the vector baked in.
//! The body clears AC, then, taken from ring 3, runs the entry speculation
//! work before the dispatcher makes its first indirect branch.
//!
//! Hard-IRQ rules in this path:
//!   * never take a sleeping or contended lock
//!   * never call into IPC, paging, or the scheduler
//!   * never allocate
//!   * the only writes are the per-grant atomic counters and the
//!     IO-APIC mask register (a pair of MMIO writes serialised by
//!     a short spin-lock per chip)

macro_rules! broker_irq_entry {
    ($name:ident, $vector:expr) => {
        pub extern "x86-interrupt" fn $name(frame: InterruptStackFrame) {
            crate::arch::x86_64::interrupt::clear_ac();
            crate::security::hardening::speculation::gate_entry(frame.code_segment);
            dispatch::on_vector($vector);
        }
    };
}

pub(super) use broker_irq_entry;

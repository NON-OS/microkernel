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

//! Whether a user fault landed in a guard page of the faulting process.
//!
//! A not-present user fault is otherwise filled with a zero page, wherever it
//! lands. A guard page (`MmapVa::reserve_guarded`: a thread stack, a surface
//! view) is unmapped so that an overrun faults, and filling it made the guard
//! a page of the overrun: a thread that ran off its stack carried on into the
//! heap below. Asked before the fault is handed to the paging manager.

use super::table::PROCESS_TABLE;

/// True when `addr` is a guard page of the running process. Called with
/// interrupts masked from a fault taken in user mode, so this CPU holds no
/// kernel lock; each wait still answers TLB shootdowns, since another CPU
/// may hold the table while it waits for this one's acknowledgement.
pub fn in_guard_page(addr: u64) -> bool {
    let Some(pid) = super::api::current_pid() else { return false };
    let pcb = loop {
        if let Some(found) = PROCESS_TABLE.try_find_by_pid(pid) {
            break found;
        }
        crate::smp::serve_shootdowns();
        core::hint::spin_loop();
    };
    let Some(pcb) = pcb else { return false };
    loop {
        if let Some(va) = pcb.mmap_va.try_lock() {
            return va.is_guard(addr);
        }
        crate::smp::serve_shootdowns();
        core::hint::spin_loop();
    }
}

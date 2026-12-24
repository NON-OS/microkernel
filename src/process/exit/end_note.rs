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

//! The serial line a driver's end gets from the kernel (`end_rule`):
//! `[EXIT] driver.e1000_0 status 2: no device present, not started`.

use super::end_rule::{dma_note, told, words, EXIT_GAVE_UP};
use crate::process::core::Pid;

pub(super) fn note(pid: Pid, status: i32, by_signal: bool) {
    let Some(pcb) = crate::process::core::PROCESS_TABLE.find_by_pid(pid) else {
        return;
    };
    // Never wait on the name: this runs on the exit path, fault handlers too.
    let Some(name) = pcb.name.try_lock() else {
        return;
    };
    // Every end of a boot-disk driver, told or not: the boot disk rule
    // reads it (block_device/end_slot.rs).
    crate::hardware::block_device::driver_ended(name.as_str(), pid, status, by_signal);
    if !told(&name, status, by_signal) {
        return;
    }
    // Asked only of a driver that gave up: that is its own exit call, never
    // a fault handler, so reading the IOMMU state cannot wait on one.
    let note = match status {
        EXIT_GAVE_UP => dma_note(
            status,
            crate::memory::iommu::capabilities().enforcing,
            crate::memory::iommu::no_iommu::holds(),
        ),
        _ => "",
    };
    let line =
        alloc::format!("[EXIT] {} status {}: {}{}", name.as_str(), status, words(status), note);
    drop(name);
    crate::sys::serial::println(line.as_bytes());
}

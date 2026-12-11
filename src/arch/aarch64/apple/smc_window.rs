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
//! The mailbox of the SMC at its device alias: the boot mapped it as device
//! memory (`mmu::boot_devices`), at +0x8000 in the ASC window the stage
//! described. Built with nonos-apple-smc-probe, for a first boot on a new
//! machine, `probe_and_report` wakes the SMC and prints where its shared
//! buffer and RTKit buffers lie, which is how the SMC SRAM of the M5 is found;
//! nothing else wakes the SMC until power-off through it is proven.

use spin::Once;

use crate::arch::fdt::FdtError;

/// The mailbox in the ASC window: its offset and length.
pub const MAILBOX: (u64, u64) = (0x8000, 0x4000);

static BASE: Once<u64> = Once::new();

/// Keep the ASC window base of the SMC from boot. Set once.
pub fn describe(smc: Result<Option<(u64, u64)>, FdtError>) {
    if let Ok(Some((base, _))) = smc {
        BASE.call_once(|| base);
    }
}

#[cfg(feature = "nonos-apple-smc-probe")]
pub fn probe_and_report() {
    use super::asc_window::AscWindow;
    use super::smc_probe::probe;
    use crate::arch::aarch64::mmu::pointer::device;
    use crate::sys::serial::Line;

    let Some(&base) = BASE.get() else {
        Line::new().str(b"[SMC] the device tree names no SMC").end();
        return;
    };
    let va = device::<u8>(base + MAILBOX.0, 0) as u64;
    // SAFETY: the boot mapped the mailbox as device memory at this alias
    // (`mmu::boot_devices`), MAILBOX.1 bytes long, and it stays mapped.
    let Some(regs) = (unsafe { AscWindow::new(va, MAILBOX.1) }) else { return };
    let deadline = crate::time::monotonic_ns().saturating_add(2_000_000_000);
    match probe(regs, || crate::time::monotonic_ns() >= deadline) {
        Ok(p) => {
            Line::new().str(b"[SMC] shared buffer at ").hex(p.shmem).end();
            for n in &p.buffers.named[..p.buffers.count] {
                Line::new()
                    .str(b"[SMC] RTKit buffer ep=")
                    .hex(u64::from(n.endpoint))
                    .str(b" at ")
                    .hex(n.at)
                    .str(b" bytes=")
                    .hex(n.bytes)
                    .end();
            }
        }
        Err(_) => Line::new().str(b"[SMC] no answer to INITIALIZE").end(),
    }
}

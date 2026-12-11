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
//! machine, `probe_and_report` wakes the SMC and shows on the panel and
//! the serial port where its shared buffer and RTKit buffers lie, which is how the SMC SRAM of the M5 is found;
//! nothing else wakes the SMC until power-off through it is proven.

// Pre-MMU safe: no atomic swap while the boot CPU runs untranslated.
use crate::arch::aarch64::boot_cell::BootOnce as Once;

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

    let Some(&base) = BASE.get() else {
        crate::sys::boot_log::ok("SMC", "the device tree names no SMC");
        return;
    };
    let va = device::<u8>(base + MAILBOX.0, 0) as u64;
    // SAFETY: the boot mapped the mailbox as device memory at this alias
    // (`mmu::boot_devices`), MAILBOX.1 bytes long, and it stays mapped.
    let Some(regs) = (unsafe { AscWindow::new(va, MAILBOX.1) }) else { return };
    let deadline = crate::time::monotonic_ns().saturating_add(2_000_000_000);
    match probe(regs, || crate::time::monotonic_ns() >= deadline) {
        Ok(p) => {
            show(b"shared buffer at ", p.shmem, None);
            for n in &p.buffers.named[..p.buffers.count] {
                show(b"RTKit buffer at ", n.at, Some(n.bytes));
            }
        }
        Err(_) => crate::sys::boot_log::ok("SMC", "no answer to INITIALIZE"),
    }
}

/// One line to the serial port and the panel, which a first boot is read
/// from: `what`, the address, and a length when there is one, in hex.
#[cfg(feature = "nonos-apple-smc-probe")]
fn show(what: &[u8], at: u64, bytes: Option<u64>) {
    let mut buf = [0u8; 64];
    let mut n = 0;
    let mut put = |b: &[u8]| {
        for &c in b {
            if let Some(slot) = buf.get_mut(n) {
                *slot = c;
                n += 1;
            }
        }
    };
    put(what);
    put(&hex(at));
    if let Some(len) = bytes {
        put(b" bytes=");
        put(&hex(len));
    }
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("?");
    crate::sys::boot_log::ok("SMC", text);
}

#[cfg(feature = "nonos-apple-smc-probe")]
fn hex(v: u64) -> [u8; 18] {
    let mut out = *b"0x0000000000000000";
    for i in 0..16 {
        out[17 - i] = b"0123456789ABCDEF"[((v >> (4 * i)) & 0xf) as usize];
    }
    out
}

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

//! The window of the Apple watchdog (`wdt.rs`) at its device alias: the boot
//! mapped it as device memory (`mmu::boot_devices`). Kept from boot, and
//! what a reboot on an Apple machine goes through. Every access is checked
//! against the registers' extent, and before the first, the MMU is asked
//! whether the window is mapped where the watchdog is.

use core::ptr::{read_volatile, write_volatile};

// Pre-MMU safe: no atomic swap while the boot CPU runs untranslated.
use crate::arch::aarch64::boot_cell::BootOnce as Once;

use super::wdt::{Wdt, WdtRegs, RESET_WAIT_MS, WINDOW_LEN};
use crate::arch::aarch64::mmu::pointer::device;
use crate::arch::aarch64::mmu::translation::translate_stage1_write;
use crate::arch::fdt::FdtError;

static WINDOW: Once<u64> = Once::new();

#[derive(Clone, Copy)]
struct Window(u64);

impl WdtRegs for Window {
    fn read32(&self, offset: u64) -> u32 {
        if !offset.is_multiple_of(4) || offset + 4 > WINDOW_LEN {
            return 0;
        }
        // SAFETY: the boot mapped the window of the watchdog as device memory
        // at this alias, and the register lies 4-byte aligned inside it.
        unsafe { read_volatile(device::<u32>(self.0, offset)) }
    }

    fn write32(&self, offset: u64, value: u32) {
        if !offset.is_multiple_of(4) || offset + 4 > WINDOW_LEN {
            return;
        }
        // SAFETY: the boot mapped the window of the watchdog as device memory
        // at this alias, and the register lies 4-byte aligned inside it.
        unsafe { write_volatile(device::<u32>(self.0, offset), value) }
    }
}

/// Keep the window of the watchdog from boot, if it holds the registers. Set
/// once.
pub fn describe(wdt: Result<Option<(u64, u64)>, FdtError>) {
    if let Ok(Some((base, size))) = wdt {
        if size >= WINDOW_LEN && base.checked_add(size).is_some() {
            WINDOW.call_once(|| base);
        }
    }
}

/// The window first and last register reach the watchdog through the
/// the device mapping of the boot: the MMU, asked, puts both where they belong.
fn mapped(base: u64) -> bool {
    let at =
        |off: u64| translate_stage1_write(device::<u8>(base, off) as u64).ok() == Some(base + off);
    at(0) && at(WINDOW_LEN - 4)
}

/// Restart the machine through the watchdog. Returns only if there is
/// none, or if the machine is still running RESET_WAIT_MS after asking.
pub fn restart() {
    let Some(&base) = WINDOW.get() else { return };
    if !mapped(base) {
        crate::sys::serial::println(
            b"[WDT] the watchdog's window is not mapped; not restarting through it",
        );
        return;
    }
    Wdt::new(Window(base)).restart();
    let until = crate::time::monotonic_ns().saturating_add(u64::from(RESET_WAIT_MS) * 1_000_000);
    while crate::time::monotonic_ns() < until {
        core::hint::spin_loop();
    }
    crate::sys::serial::println(b"[WDT] the watchdog did not reset the machine");
}

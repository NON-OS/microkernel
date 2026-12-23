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

//! The watchdog (`/arm-io/wdt`, `wdt,s5l8960x`), read from the ADT and
//! written into the tree of the kernel as Asahi Linux binding names it
//! (`apple,wdt`, at 201be96): the window its registers lie in, which the
//! kernel restarts the machine through. A node of another kind, or a
//! window shorter than the registers, is not written.
//!
//! iBoot hands over with the watchdog armed, so a stage that does not feed
//! it is reset seconds after entry, and iBoot counts each reset as a failed
//! boot. m1n1 writes 0 to its control register first thing (AsahiLinux/m1n1,
//! src/wdt.c, `wdt_disable`); `disarm` does the same, by the node path
//! alone, whatever compatible strings the machine gives it. Versions 2 and 3
//! of the watchdog, 3 on the M5, have a second timer, and m1n1 (at 1c6e5d8)
//! then writes 0 at the start of the third window too.

use crate::adt::{Adt, Lineage};
use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::{reg2, Name};

/// The bytes of the window the driver of the kernel reaches (wdt.rs).
const WINDOW_LEN: u64 = 0x20;
/// The control register of the timer iBoot arms (WD1_CTRL in wdt.rs).
const CTRL: u64 = 0x1c;

/// The control register to clear, None when the ADT has no watchdog window.
pub fn ctrl(adt: &Adt<'_>) -> Option<u64> {
    let (base, size) = Lineage::<4>::of(adt, "/arm-io/wdt")?.reg(0).ok()?;
    (size >= WINDOW_LEN && base.checked_add(size).is_some()).then_some(base + CTRL)
}

/// The control register of the second timer, None when `wdt-version` is not
/// one that has it or its window cannot hold the register.
pub fn second_ctrl(adt: &Adt<'_>) -> Option<u64> {
    let l = Lineage::<4>::of(adt, "/arm-io/wdt")?;
    if !matches!(l.node().u32("wdt-version"), Ok(2 | 3)) {
        return None;
    }
    let (at, size) = l.reg(2).ok()?;
    (size >= 4 && at % 4 == 0 && at.checked_add(size).is_some()).then_some(at)
}

/// Clear the watchdog control registers, MMU off: the timers stop counting
/// and no longer reset the SoC. Nothing is written without a window.
pub fn disarm(adt: &Adt<'_>) {
    for at in [ctrl(adt), second_ctrl(adt)].into_iter().flatten() {
        // SAFETY: `ctrl` and `second_ctrl` placed the register inside a
        // watchdog window the ADT gives, 4-byte aligned; with the MMU off the
        // access is Device.
        unsafe { core::ptr::write_volatile(at as *mut u32, 0) };
    }
}

/// The first window of the watchdog, None when the ADT has none the kernel can
/// drive.
pub fn find(adt: &Adt<'_>) -> Option<(u64, u64)> {
    let l = Lineage::<4>::of(adt, "/arm-io/wdt")?;
    if !l.node().is_compatible("wdt,s5l8960x") {
        return None;
    }
    let (base, size) = l.reg(0).ok()?;
    (size >= WINDOW_LEN && base.checked_add(size).is_some()).then_some((base, size))
}

pub fn write(w: &mut FdtWriter<'_>, (base, size): (u64, u64)) -> Result<(), FdtWriteError> {
    w.begin_node(Name::new("watchdog", Some(base)).as_str())?;
    w.prop_strings("compatible", &["apple,wdt"])?;
    w.prop_cells("reg", &reg2(base, size))?;
    w.end_node()
}

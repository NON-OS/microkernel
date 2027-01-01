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

//! Shared lines: an event read names the line and masks it, so a line the
//! kernel has no handler for, or an event of no known kind, is said once and
//! stays masked; opening a line unmasks it, and closing it keeps it masked past
//! its end of interrupt.

use core::sync::atomic::{AtomicBool, Ordering};

use super::setup::AIC;
use crate::arch::aarch64::apple::aic::Taken;
use crate::arch::aarch64::apple::aic_event::{HIGH_BASE, LINE_END, LOW_END};
use crate::arch::aarch64::apple::aic_open::OpenLines;
use crate::arch::aarch64::gic;
use crate::arch::aarch64::gic::intid::{AIC_BASE, AIC_END, LINES};
use crate::sys::sync::IrqMutex;

// Every line the AIC numbers has a handler slot in the table of the GIC driver.
const _: () = assert!(LOW_END == LINES && HIGH_BASE == AIC_BASE && LINE_END == AIC_END);

pub(in super::super) fn take_irq() -> Option<u32> {
    let aic = AIC.get()?;
    match aic.take() {
        Taken::Line(line) => {
            super::first_line::say_first(line);
            Some(line)
        }
        Taken::Nothing | Taken::StrayIpi => None,
        // Masked by the read and left so: said once, never served.
        Taken::Stranded { die, irq } => {
            say_once(
                &STRANDED,
                b"[AIC] an interrupt with no kernel line stays masked: die ",
                die,
                b" irq ",
                irq,
            );
            None
        }
        Taken::Unknown(raw) => {
            say_once(&UNKNOWN, b"[AIC] an event of no kind this kernel knows: ", raw, b"", 0);
            None
        }
    }
}

static STRANDED: AtomicBool = AtomicBool::new(false);
static UNKNOWN: AtomicBool = AtomicBool::new(false);
static UNCLAIMED: AtomicBool = AtomicBool::new(false);

// Held over each mask write and the bit that goes with it, so an end of
// interrupt on one CPU never undoes a close on another.
static OPEN: IrqMutex<OpenLines> = IrqMutex::new(OpenLines::new());

fn say_once(said: &AtomicBool, what: &[u8], a: u32, then: &[u8], b: u32) {
    if said.swap(true, Ordering::Relaxed) {
        return;
    }
    let mut line = crate::sys::serial::Line::new();
    line.str(what).hex(u64::from(a));
    if !then.is_empty() {
        line.str(then).hex(u64::from(b));
    }
    line.end();
}

/// Let a shared line through. IPIs and the tick have nothing to open at the
/// AIC: the fast IPI is never masked, and the timer masks itself.
pub(in super::super) fn open(line: u32) {
    if let Some(aic) = AIC.get() {
        OPEN.lock().open(aic, line);
    }
}

/// Mask a shared line until it is opened again. False when it is not one.
pub(in super::super) fn close(line: u32) -> bool {
    AIC.get().is_some_and(|aic| OPEN.lock().close(aic, line))
}

pub(in super::super) fn line_of(die: u32, irq: u32) -> Option<u32> {
    AIC.get()?.line_of(die, irq)
}

pub(in super::super) fn reaches(line: u32) -> bool {
    AIC.get().is_some_and(|aic| aic.reaches(line))
}

pub(super) fn finish(line: u32) {
    if let Some(aic) = AIC.get() {
        OPEN.lock().finish(aic, line);
    }
}

/// A shared line was taken and no handler held it: its holder let go of it on
/// another CPU meanwhile. It stays masked. One claimed again since is left to
/// its new holder, who opens it under the same lock. False for an IPI or the
/// tick, which nothing lets go of.
pub(in super::super) fn close_unclaimed(line: u32) -> bool {
    let Some(aic) = AIC.get().filter(|aic| aic.reaches(line)) else { return false };
    let mut open = OPEN.lock();
    let unclaimed = open.is_open(line) && !gic::irq_handled(line);
    if unclaimed {
        open.close(aic, line);
    }
    drop(open);
    if unclaimed {
        say_once(&UNCLAIMED, b"[AIC] an open line with no handler is closed: ", line, b"", 0);
    }
    true
}

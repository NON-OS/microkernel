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

//! Shared lines and messages of a GIC whose holder may be another CPU than
//! the one an interrupt goes to. A holder that lets go while the interrupt is
//! already taken elsewhere leaves it with no handler: that line is closed and
//! said once, and a message, an edge the ITS no longer sends, is only said.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::arch::aarch64::gic;
use crate::arch::aarch64::gic::intid::{is_lpi, is_spi};
use crate::sys::sync::IrqMutex;

// Held over a line being opened, and over finding one with no handler and
// closing it. A claim puts its handler in place before it opens the line, so
// a line claimed meanwhile is either seen here or opened after.
static OPENING: IrqMutex<()> = IrqMutex::new(());

static UNCLAIMED: AtomicBool = AtomicBool::new(false);

pub(super) fn open(line: u32) {
    let _opening = OPENING.lock();
    gic::enable_irq(line);
}

/// `line` was taken and no handler held it. False for an IPI, a line of the
/// CPU itself or a number the kernel never hands out: nothing lets go of those.
pub(super) fn close_unclaimed(line: u32) -> bool {
    if !is_spi(line) && !is_lpi(line) {
        return false;
    }
    let opening = OPENING.lock();
    let unclaimed = !gic::irq_handled(line);
    if unclaimed {
        gic::disable_irq(line);
    }
    drop(opening);
    if unclaimed && !UNCLAIMED.swap(true, Ordering::Relaxed) {
        let mut said = crate::sys::serial::Line::new();
        said.str(b"[GIC] an interrupt with no handler is closed: ").dec(u64::from(line)).end();
    }
    true
}

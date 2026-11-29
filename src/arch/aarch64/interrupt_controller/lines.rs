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

//! The kernel's own interrupt lines: claiming one for a handler, opening it,
//! and serving it.
//!
//! A line is numbered as the GIC numbers its INTIDs: 0 to 15 are IPIs, 16 to
//! 31 belong to each CPU, and shared lines start at 32. A controller that
//! numbers its sources otherwise maps them onto these.
//!
//! Which handler holds a line is kept in one table whichever controller
//! stands behind it; it lives with the GIC driver, which had it first, and
//! touches no GIC register.

use super::apple_aic;
use crate::arch::aarch64::gic;

pub fn claim(line: u32, handler: fn(u32)) -> Result<(), &'static str> {
    gic::register_irq_handler(line, handler).map_err(|_| "the interrupt line is already claimed")
}

/// Whether `handler` is the kernel's handler for `line`.
pub fn held_by(line: u32, handler: fn(u32)) -> bool {
    gic::irq_held_by(line, handler)
}

pub fn open(line: u32) {
    if apple_aic::active() {
        apple_aic::open(line);
    } else {
        gic::enable_irq(line);
    }
}

/// Run the handler claimed for `line`. False when none is.
pub fn serve(line: u32) -> bool {
    gic::dispatch_irq(line)
}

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

//! The interrupt lines of the kernel and of the devices it hands to capsules:
//! claiming one for a handler, opening and masking it, and serving it.
//!
//! A line is numbered as the GIC numbers its INTIDs: 0 to 15 are IPIs, 16 to
//! 31 belong to each CPU, and shared lines start at 32. A controller that
//! numbers its sources otherwise maps them onto these.
//!
//! Which handler holds a line is kept in one table whichever controller
//! stands behind it; it lives with the GIC driver, which had it first, and
//! touches no GIC register.

use super::{apple_aic, gic_lines};
use crate::arch::aarch64::gic;
use crate::arch::fdt::find::platform::IrqSource;

/// The line of an interrupt the device tree names, `None` when the controller
/// in service does not have it.
pub fn line_of(source: IrqSource) -> Option<u32> {
    match source {
        IrqSource::Spi(intid) => (!apple_aic::active()).then_some(intid),
        IrqSource::Aic { die, number } if apple_aic::active() => apple_aic::line_of(die, number),
        IrqSource::Aic { .. } => None,
    }
}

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
        gic_lines::open(line);
    }
}

/// Keep `line` from being delivered until it is opened again.
pub fn mask(line: u32) {
    if apple_aic::active() {
        apple_aic::close(line);
    } else {
        gic::disable_irq(line);
    }
}

/// Whether `line` is one a device can raise on the controller in service.
pub fn is_shared(line: u32) -> bool {
    if apple_aic::active() {
        apple_aic::reaches(line)
    } else {
        gic::intid::is_spi(line)
    }
}

/// Set the trigger of a shared line, which leaves it masked. An AIC has no
/// trigger to set: both kinds its binding allows come the same way.
pub fn set_trigger(line: u32, edge: bool) -> Result<(), &'static str> {
    if apple_aic::active() {
        return apple_aic::close(line).then_some(()).ok_or("not a line of the AIC");
    }
    gic::configure_spi(line, edge)
}

/// Run the handler claimed for `line`. False when none is and none could have
/// let go of it.
pub fn serve(line: u32) -> bool {
    if gic::dispatch_irq(line) {
        return true;
    }
    if apple_aic::active() {
        apple_aic::close_unclaimed(line)
    } else {
        gic_lines::close_unclaimed(line)
    }
}

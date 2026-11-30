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

//! Taking an interrupt from the controller and finishing it.
//!
//! The exception vectors come here, never to a controller's driver: what an
//! IRQ or FIQ means, and how it is finished, belongs to whichever controller
//! boot brought up: the GIC, or an Apple AIC (`apple_aic`).

use super::apple_aic;
use crate::arch::aarch64::gic::{self, GicVersion};

/// An interrupt taken from the controller, to be served and then finished.
/// `line` is the number the kernel's handlers are registered under; what the
/// controller needs back to finish it stays inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    pub line: u32,
    acked: Acked,
}

/// What the controller that handed an interrupt out needs back to finish it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Acked {
    Gic(gic::Acked),
    /// The AIC finishes a line by unmasking it, so the line is all it needs.
    Aic,
}

/// What a FIQ turned out to be.
pub enum Fiq {
    Taken(Taken),
    /// The controller says nothing is pending: the source withdrew between
    /// the signal and the read. Nothing to serve.
    Withdrawn,
    /// No source this kernel knows of raised it.
    Unexplained,
}

/// The interrupt this CPU was already serving when another was taken, put
/// back by `leave`.
#[must_use]
pub struct Outer(u32);

pub fn take_irq() -> Option<Taken> {
    if apple_aic::active() {
        return apple_aic::take_irq().map(|line| Taken { line, acked: Acked::Aic });
    }
    gic::acknowledge_interrupt().map(taken)
}

pub fn take_fiq() -> Fiq {
    if apple_aic::active() {
        return match apple_aic::take_fiq() {
            apple_aic::Fiq::Line(line) => Fiq::Taken(Taken { line, acked: Acked::Aic }),
            apple_aic::Fiq::Withdrawn => Fiq::Withdrawn,
            apple_aic::Fiq::Unexplained => Fiq::Unexplained,
        };
    }
    match gic::acknowledge_fiq() {
        Some(acked) => Fiq::Taken(taken(acked)),
        // Only a GICv3 can answer a FIQ with "spurious"; under GICv2 nothing
        // this kernel set up signals one.
        None if gic::chosen_version() == Some(GicVersion::V3) => Fiq::Withdrawn,
        None => Fiq::Unexplained,
    }
}

/// Mark `taken` as the interrupt this CPU is serving, returning the one it
/// was serving before.
pub fn enter(taken: Taken) -> Outer {
    match taken.acked {
        Acked::Gic(acked) => Outer(gic::enter_service(acked)),
        Acked::Aic => Outer(apple_aic::enter(taken.line)),
    }
}

/// Finish the interrupt this CPU is serving, if a handler has not already.
pub fn complete() {
    if apple_aic::active() {
        apple_aic::complete();
    } else {
        gic::complete_interrupt();
    }
}

pub fn leave(outer: Outer) {
    if apple_aic::active() {
        apple_aic::leave(outer.0);
    } else {
        gic::leave_service(outer.0);
    }
}

fn taken(acked: gic::Acked) -> Taken {
    Taken { line: acked.intid, acked: Acked::Gic(acked) }
}

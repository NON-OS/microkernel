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

//! The Apple AIC behind `interrupt_controller`, chosen when the device tree
//! names one.
//!
//! Shared lines come from the AIC: an event read names the interrupt and
//! masks it, and unmasking it is its end of interrupt. Everything a core
//! owns comes as a FIQ from the core itself, with no register that says
//! which source raised it: the fast IPI and the EL1 timers. A fast IPI
//! carries no number, so the kind of IPI is published first in the target
//! pending word, as Linux does, and the target serves each kind under the
//! line the GIC would have used for it.
//!
//! Lines keep the numbering of the GIC, IPIs 0 to 15 and shared lines from 32,
//! with more of them than a GIC has (`aic_event::line_of`); the tick is served
//! on whatever line the timer node gave it. Nothing here has run on Apple hardware.

mod fiq;
mod first_line;
mod ipi;
mod lines;
mod reached;
mod service;
mod setup;

pub(super) use fiq::{take_fiq, Fiq};
pub(super) use ipi::{broadcast_ipi, send_ipi};
pub(super) use lines::{close, close_unclaimed, line_of, open, reaches, take_irq};
pub(super) use reached::say_reached;
pub(super) use service::{complete, enter, leave};
pub(super) use setup::{active, bring_up, bring_up_cpu};

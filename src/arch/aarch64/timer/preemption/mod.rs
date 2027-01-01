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

//! The preemption tick of the scheduler on the interrupt of the physical timer.

#[cfg(feature = "nonos-proof-timer-fiq")]
mod fiq_proof;
mod handler;
mod install;
mod rest;
mod rest_rule;
mod state;

#[cfg(feature = "nonos-proof-timer-fiq")]
pub use fiq_proof::count_fiq_tick;
pub use install::{arm_on_secondary, install_on_cpu};
pub use rest::{rest, resume};
pub use state::{configure, is_preemption_tick, tick_line};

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

//! The aarch64 IRQ broker: shared lines the device tree routes, on a GIC or an
//! Apple AIC, and MSI or MSI-X through the ITS or GICv2m; declares bind, ack,
//! poll, wait, release and trampoline and re-exports them.

// aarch64 IRQ broker: INTx and platform interrupts as the shared lines the
// device tree routes, on whichever controller is in service, and MSI or MSI-X
// through the ITS or GICv2m frame it names. PPIs and SGIs are kernel-owned
// and not delegatable to capsules.
#![cfg(target_arch = "aarch64")]

mod ack;
mod bind;
mod line_live;
mod message;
mod pending;
mod pending_alloc;
mod pending_find;
mod poll;
mod release;
mod trampoline;
mod trigger;
mod validate;
mod wait;

// The x86 broker request checks and capability code are mounted below
// this module and name the shared request types from here.
use super::types;

pub use ack::ack_grant;
pub use bind::bind;
pub use poll::poll;
pub use release::{release_all_for_pid, release_for_device, unmap_grant};
pub use wait::{wait_arm, wait_disarm};

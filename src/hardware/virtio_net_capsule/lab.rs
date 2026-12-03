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
//! The lab card's driver: a lab build's second virtio-net driver, the same
//! signed capsule as driver.virtio_net0 under the instance endpoints its
//! manifest declares, with its own liveness.
//!
//! It is a process of its own, so it holds one function's claim and DMA
//! domain and no more. Which function is the kernel's choice, not the
//! driver's: its scope row admits only the card at the location the kernel
//! was built with, and the uplink driver's row every virtio-net function but
//! that one (broker/scope_table.rs). With nothing at that location, its
//! claims are all refused and it exits; it never takes another card.
//! held_cards.rs holds it to net.raw alone.

mod driver;
mod location;

pub use driver::{lab_state, spawn_driver_virtio_net_lab_capsule};

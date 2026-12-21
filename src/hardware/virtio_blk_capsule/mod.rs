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

//! Kernel-side glue for the virtio-blk userland driver capsule.
//! Embed, spawn one instance per virtio-blk function, and a thin IPC
//! client per instance that mirrors the userland endpoint surface
//! (healthcheck, capacity, read_blocks, write_blocks, flush, serial). The kernel does not touch the device:
//! the capsule speaks broker syscalls and owns the queue.

mod capability;
pub mod client;
mod embed;
mod error;
pub mod instances;
mod protocol;
mod spawn;
mod state;

pub(crate) use client::leave_leg;
pub(in crate::hardware) use client::write_blocks;
pub use client::{capacity, flush, healthcheck, read_blocks, serial};
pub use error::DriverBlkError;
pub use spawn::{spawn_driver_virtio_blk_capsule, SpawnError, SPAWNS};
pub use state::{shared_state, started, STATE_FNS};

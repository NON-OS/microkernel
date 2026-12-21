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

//! Kernel-side glue for the NVMe userland driver capsule.
//! The kernel embeds and spawns the signed capsule, then speaks the
//! admin/status and block I/O IPC contract (capacity, read_blocks,
//! write_blocks, flush). PCIe claim, BAR0 mapping, MSI-X, admin and
//! NVM I/O queue DMA, and the command path stay inside `driver.nvme0`.
//! Callers count 512-byte sectors; the client maps them onto the
//! namespace LBAs (`client::lba_map`), so a 4096-byte-LBA drive is
//! addressed like any other.

mod capability;
pub mod client;
mod embed;
mod error;
mod protocol;
mod spawn;
mod state;

pub(crate) use client::leave_leg;
pub(in crate::hardware) use client::write_blocks;
pub use client::{
    capacity, controller_info, flush, healthcheck, identify_controller, identify_namespace,
    lba_bytes, lba_size_addressable, read_at, read_blocks, smart_health, NvmeControllerIdentity,
    NvmeControllerInfo, NvmeNamespaceIdentity, NvmeSmartHealth,
};
pub use error::DriverNvmeError;
pub use spawn::{spawn_driver_nvme_capsule, SpawnError};
pub use state::shared_state;

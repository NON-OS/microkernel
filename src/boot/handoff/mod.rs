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

//! The boot handoff: the record the loader passes to the kernel, its
//! checks and the accessors the kernel reads it through.

pub mod api;
pub mod kernel_handoff;
pub mod types;

pub(crate) use api::read_setup;
pub use api::{
    boot_profile, chipset_bridge, get_handoff, hardened_boot, init_handoff, install_requested,
    is_initialized, network_allowed, plausible, root_bus, setup, total_memory, wipe_boot_seed,
    BootProfile, HandoffError,
};
pub use kernel_handoff::{
    ArchSpecificHandoff, CpuTopology, EarlyConsole, Framebuffer, KernelHandoff, Measurement,
    MemoryHandoff, TimingHandoff,
};
pub use types::{flags, memory_type, pixel_format};
pub use types::{truncate_cmdline, validate_cmdline_len, HANDOFF_MAGIC, HANDOFF_VERSION};
pub use types::{
    AcpiInfo, BootHandoffV1, FirmwareEntry, FirmwareHandoff, FirmwareType, FramebufferInfo,
    Measurements, MemoryMap, MemoryMapEntry, Module, Modules, RngSeed, SmbiosInfo, Timing,
    ZkAttestation, MAX_CMDLINE, MAX_FIRMWARE_ENTRIES,
};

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

//! The handoff record's parts: memory map, framebuffer, firmware, ACPI and
//! SMBIOS pointers, measurements, the RNG seed and boot evidence.

pub mod boot_evidence;
pub mod boot_media;
pub mod constants;
pub mod dma;
pub mod dma_owner;
pub mod dma_pass;
pub mod dma_plan;
pub mod dma_root;
pub mod dma_rule;
pub mod dma_scanout;
pub mod dma_steps;
mod dma_verdict;
pub mod firmware;
pub mod flag_names;
pub mod floor_approval;
pub mod framebuffer;
pub mod handoff;
pub mod info;
mod layout;
pub mod loader_measurement;
pub mod map_window;
pub mod memory;
mod memory_read;
pub mod proof_said;
pub mod refusal;
mod refusal_says;
pub mod rollback;
pub mod rollback_rule;
pub mod security;
pub mod setup;

pub use boot_evidence::{
    MODULE_KIND_BOOT_ROOT_RECORD, MODULE_KIND_BOOT_TRAILER, MODULE_KIND_DISK_MIRROR,
    MODULE_KIND_LOADER_IMAGE, MODULE_KIND_STORE, MODULE_KIND_TCG_LOG, STORE_FROM_BOOT_DISK,
};
pub use boot_media::{BootMedia, BOOT_MEDIA_LEN, BOOT_MEDIA_USB, MODULE_KIND_BOOT_MEDIA};
pub use constants::{flags, pixel_format, HANDOFF_MAGIC, HANDOFF_VERSION};
pub use constants::{truncate_cmdline, validate_cmdline_len};
pub use dma::{
    DmaHandoff, DmaMaster, DMA_FLAG_OVERFLOW, DMA_HANDOFF_MAGIC, DMA_PREBOOT_NONE, DMA_PREBOOT_ON,
    DMA_PREBOOT_UNREADABLE, DMA_REASON_BOOT_DISK, DMA_REASON_SCANOUT, DMA_REASON_UNSTOPPED,
    MAX_DMA_MASTERS,
};
pub use firmware::{FirmwareEntry, FirmwareHandoff, FirmwareType, MAX_FIRMWARE_ENTRIES};
pub use floor_approval::{floor_approval_shaped, MODULE_KIND_FLOOR_APPROVAL};
pub use framebuffer::FramebufferInfo;
pub use handoff::BootHandoffV1;
pub use info::{AcpiInfo, Module, Modules, SmbiosInfo, Timing};
pub use loader_measurement::MODULE_KIND_LOADER_MEASUREMENT;
pub use memory::{memory_type, MemoryMap, MemoryMapEntry};
pub use refusal::{refusal, FbRefusal};
pub use rollback::{RollbackRecord, MODULE_KIND_ROLLBACK, ROLLBACK_LEN};
pub use security::{AttestPolicy, Measurements, RngSeed, ZkAttestation};

pub const MAX_CMDLINE: usize = constants::MAX_CMDLINE_LEN;

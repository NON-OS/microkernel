// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

mod bootinfo;
mod config;
mod exit;
mod jump;
pub mod prepare;
mod timing;
pub mod types;

pub use bootinfo::{build_bootinfo, BootInfoParams, BootModeFlags, ZeroStateBootInfo};
pub use config::get_acpi_rsdp;
pub use exit::exit_and_jump;
#[cfg(target_arch = "x86_64")]
pub use jump::jump_to_kernel;
pub use jump::{copy_memory_map, finalize_mmap, settle_delay, MemoryMapEntry};
pub use prepare::{
    allocate_handoff_resources, build_handoff_flags, detect_cpu_security_features,
    estimate_tsc_frequency, HandoffAllocations,
};
pub use timing::get_uefi_time_epoch;
pub use types::{BootHandoffV1, CryptoHandoff, ZkAttestation, HANDOFF_MAGIC, HANDOFF_VERSION};

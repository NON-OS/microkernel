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

//! The kernel boot entry sequence: per-arch firmware, memory and framebuffer
//! init, entropy, heap, DMA protection, runtime and core services, the boot
//! refusals, `microkernel_init` and `microkernel_main`.

mod fatal;
mod init_arch_firmware;
mod init_arch_framebuffer;
mod init_arch_memory_and_framebuffer;
mod init_boot_entropy;
mod init_core_services;
mod init_dma_protection;
mod init_extended_state;
mod init_heap_region;
mod init_runtime;
mod init_vm_and_protection;
mod install_refusal;
mod loader_refusal;
#[cfg(target_arch = "aarch64")]
mod loader_seed;
mod microkernel_init;
mod microkernel_main;
mod report_sections;

pub use microkernel_init::microkernel_init;
pub use microkernel_main::microkernel_main;

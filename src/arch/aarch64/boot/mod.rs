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

//! aarch64 boot: the path from the loader through relocation, device tree
//! parsing, memory and MMU setup to bring-up of every CPU, and the refusal
//! that stops a boot that cannot go on.

mod acpi;
mod console_rule;
mod core_entry;
pub mod dtb_adapter;
pub mod entry;
mod finish;
mod high;
pub mod info;
mod init;
mod loader;
mod memory;
pub mod multicore;
pub(crate) mod panel;
mod panel_draw;
pub(crate) mod panel_rows;
mod pci_windows;
mod platform_windows;
mod refuse;
mod relocate;
pub mod stack;
mod start_clock;
#[cfg(any(
    feature = "nonos-trap-proof-sp0",
    feature = "nonos-trap-proof-kernel-abort",
    feature = "nonos-trap-proof-stack-overflow",
    feature = "nonos-trap-proof-thread-stack"
))]
mod trap_proof;
#[cfg(feature = "nonos-trap-proof-thread-stack")]
pub(crate) use trap_proof::thread_stack_overflow;

pub use acpi::acpi_rsdp;
pub use entry::kernel_entry;
pub use info::{BootInfo, MemoryRegion};
pub use init::init;
pub(crate) use memory::init_boot_memory;
pub use multicore::start_secondary_cpus;
pub(crate) use pci_windows::remap as remap_pci_windows;
pub(crate) use refuse::refuse;

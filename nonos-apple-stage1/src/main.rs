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

//! The NONOS first stage for Apple silicon.
//!
//! iBoot loads this image raw from the NONOS volume and enters it at EL2,
//! MMU off, 0x800 in, with its boot arguments in x0. The stage relocates
//! itself, reads the Apple device tree, starts every other core and parks
//! it on a spin table, writes the device tree the NONOS kernel reads, and
//! checks the kernel it carries as the UEFI loader would.

#![no_std]
#![no_main]

extern crate alloc;

mod admitted;
mod adt;
mod adt_clock;
mod adt_dart;
mod adt_dart_types;
mod adt_lineage;
mod adt_mtp;
mod adt_mtp_range;
mod adt_node;
mod adt_power;
mod adt_power_table;
mod adt_usb;
mod adt_usb_dart;
mod adt_usb_types;
mod allocator;
mod boot_args;
mod carry;
mod carry_evidence;
mod carry_firmware;
mod core_state;
mod cpu;
mod entry;
mod entry_calls;
mod entry_fault;
mod entry_memory;
mod entry_wait;
mod fbcon;
mod fdt_write;
mod fdt_write_finish;
mod fdt_write_prop;
mod handoff;
mod handoff_write;
mod heap;
mod heap_alloc;
mod heap_place;
mod kernel_check;
mod kernel_load;
mod kernel_load_elf;
mod kernel_load_elf_fields;
mod kernel_load_place;
mod kernel_tree;
mod kernel_tree_aic;
mod kernel_tree_cpus;
mod kernel_tree_dart;
mod kernel_tree_mtp;
mod kernel_tree_name;
mod kernel_tree_power;
mod kernel_tree_smc;
mod kernel_tree_wdt;
mod kernel_tree_write;
mod machine;
mod memory;
mod mmu;
mod normal_ram;
mod ram_map;
mod relocate;
#[cfg(feature = "semihosting")]
mod semihosting;
// The slots of the boot area: read once the NVMe path lands of the stage (row 0).
#[allow(dead_code)]
mod slots;
mod spmi_read;
mod stage;
mod start;
mod survey;
mod survey_usb;
mod sys;
mod wall_clock;

// The kernel checks of the UEFI loader, mounted as they are, so the stage
// reads the same image format, signs over the same message and proves the
// same attestation. image_format names itself `crate::image_format`.
#[allow(dead_code, unused_imports, clippy::op_ref)]
#[path = "../../nonos-bootloader/src/image_format/mod.rs"]
mod image_format;
#[path = "../../nonos-bootloader/src/kernel_verify/signature_message.rs"]
mod signature_message;
// Its path-only check exists only under the loader dev-attest feature,
// which the stage has not; proof_len is that of the loader, for its display, and
// the depth and epoch it re-exports are for the handoff policy of the loader.
#[allow(dead_code, unused_imports)]
#[path = "../../nonos-bootloader/src/kernel_verify/self_attest.rs"]
mod self_attest;
#[path = "../../nonos-bootloader/src/kernel_verify/self_attest_check.rs"]
mod self_attest_check;
// The rules of the loader for which kernels it places and how many bytes they
// take, and its reading of the arm64 Image header (kernel_load).
#[path = "../../nonos-bootloader/src/arch/aarch64/cpu/image_header.rs"]
mod image_header;
#[allow(dead_code)]
#[path = "../../nonos-bootloader/src/loader/core/exec/image_rules.rs"]
mod image_rules;

/// The keys the stage was built to trust (build.rs).
#[allow(dead_code)]
mod trust {
    include!(concat!(env!("OUT_DIR"), "/keys_generated.rs"));
}

/// The rollback floor this stage was built with (build.rs).
mod floor {
    include!(concat!(env!("OUT_DIR"), "/floor.rs"));
}

/// The numbers and sizes of the firmware modules, from the kernel, which
/// reads them.
#[path = "../../src/arch/aarch64/apple/firmware_modules.rs"]
mod firmware_modules;

use core::panic::PanicInfo;

/// Cores the stage keeps a stack, a spin slot and a check-in for.
pub const CORES: usize = machine::MAX_CPUS;
/// The stack of each core in the stage. Only the booting core runs Rust, and
/// the kernel checks run on it: ML-DSA-65 verification keeps its matrix
/// on the stack. The deepest the checks were seen to reach is in the
/// README; this leaves several times that.
pub const STACK: usize = 256 * 1024;

pub(crate) use crate::entry_memory::{STAGE1_CHECKIN, STAGE1_MPIDRS, STAGE1_SPIN, STAGE1_STACKS};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {
        // SAFETY: waiting for an event changes no state.
        unsafe { core::arch::asm!("wfe") };
    }
}

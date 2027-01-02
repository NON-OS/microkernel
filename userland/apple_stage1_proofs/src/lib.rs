// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the pure modules of nonos-apple-stage1. The kernel
//! device tree parser is mounted beside them, so what the stage writes is
//! read back by the code that will read it on the machine.

/// The whole handoff record as the stage builds it, so a part added to the
/// kernel record that the stage does not take fails here.
#[path = "../../../nonos-apple-stage1/src/handoff/mod.rs"]
pub mod stage_handoff;

#[path = "../../../nonos-apple-stage1/src/admitted.rs"]
pub mod admitted;
#[path = "../../../nonos-apple-stage1/src/adt.rs"]
pub mod adt;
#[path = "../../../nonos-apple-stage1/src/adt_dart.rs"]
pub mod adt_dart;
#[path = "../../../nonos-apple-stage1/src/adt_dart_types.rs"]
pub mod adt_dart_types;
#[path = "../../../nonos-apple-stage1/src/adt_lineage.rs"]
pub mod adt_lineage;
#[path = "../../../nonos-apple-stage1/src/adt_mtp.rs"]
pub mod adt_mtp;
#[path = "../../../nonos-apple-stage1/src/adt_mtp_range.rs"]
pub mod adt_mtp_range;
#[path = "../../../nonos-apple-stage1/src/adt_node.rs"]
pub mod adt_node;
#[path = "../../../nonos-apple-stage1/src/adt_power.rs"]
pub mod adt_power;
#[path = "../../../nonos-apple-stage1/src/adt_power_table.rs"]
pub mod adt_power_table;
#[path = "../../../nonos-apple-stage1/src/adt_usb.rs"]
pub mod adt_usb;
#[path = "../../../nonos-apple-stage1/src/adt_usb_dart.rs"]
pub mod adt_usb_dart;
#[path = "../../../nonos-apple-stage1/src/adt_usb_types.rs"]
pub mod adt_usb_types;
#[path = "../../../nonos-apple-stage1/src/boot_args.rs"]
pub mod boot_args;
#[path = "../../../nonos-apple-stage1/src/carry.rs"]
pub mod carry;
#[path = "../../../nonos-apple-stage1/src/carry_evidence.rs"]
pub mod carry_evidence;
#[path = "../../../nonos-apple-stage1/src/carry_firmware.rs"]
pub mod carry_firmware;
#[path = "../../../nonos-apple-stage1/src/core_state.rs"]
pub mod core_state;
#[path = "../../../nonos-apple-stage1/src/fbcon.rs"]
pub mod fbcon;
#[path = "../../../nonos-apple-stage1/src/fdt_write.rs"]
pub mod fdt_write;
#[path = "../../../nonos-apple-stage1/src/fdt_write_finish.rs"]
pub mod fdt_write_finish;
#[path = "../../../nonos-apple-stage1/src/fdt_write_prop.rs"]
pub mod fdt_write_prop;
/// The handoff pixel formats and framebuffer record, as handoff_fb uses
/// them, from the record the stage builds.
pub mod handoff {
    pub use crate::stage_handoff::{pixel_format, FramebufferInfo};
}
#[path = "../../../nonos-apple-stage1/src/adt_clock.rs"]
pub mod adt_clock;
#[path = "../../../src/arch/aarch64/apple/firmware_hidf.rs"]
pub mod firmware_hidf;
#[path = "../../../src/arch/aarch64/apple/firmware_manifest.rs"]
pub mod firmware_manifest;
#[path = "../../../src/arch/aarch64/apple/firmware_manifest_types.rs"]
pub mod firmware_manifest_types;
#[path = "../../../src/arch/aarch64/apple/firmware_modules.rs"]
pub mod firmware_modules;
#[path = "../../../nonos-apple-stage1/src/handoff_fb.rs"]
pub mod handoff_fb;
#[path = "../../../nonos-apple-stage1/src/heap.rs"]
pub mod heap;
#[path = "../../../nonos-apple-stage1/src/heap_alloc.rs"]
pub mod heap_alloc;
#[path = "../../../nonos-apple-stage1/src/heap_place.rs"]
pub mod heap_place;
/// What the installer makes of the firmware of macOS, read back here by the
/// stage and the kernel.
#[path = "../../../tools/nonos-install-mac/src/firmware/mod.rs"]
pub mod installer_firmware;
#[path = "../../../nonos-apple-stage1/src/kernel_check.rs"]
pub mod kernel_check;
#[path = "../../../nonos-apple-stage1/src/kernel_load.rs"]
pub mod kernel_load;
#[path = "../../../nonos-apple-stage1/src/kernel_load_elf.rs"]
pub mod kernel_load_elf;
#[path = "../../../nonos-apple-stage1/src/kernel_load_elf_fields.rs"]
pub mod kernel_load_elf_fields;
#[path = "../../../nonos-apple-stage1/src/kernel_load_place.rs"]
pub mod kernel_load_place;
#[path = "../../../nonos-apple-stage1/src/kernel_tree.rs"]
pub mod kernel_tree;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_aic.rs"]
pub mod kernel_tree_aic;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_cpus.rs"]
pub mod kernel_tree_cpus;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_dart.rs"]
pub mod kernel_tree_dart;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_mtp.rs"]
pub mod kernel_tree_mtp;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_name.rs"]
pub mod kernel_tree_name;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_power.rs"]
pub mod kernel_tree_power;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_smc.rs"]
pub mod kernel_tree_smc;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_wdt.rs"]
pub mod kernel_tree_wdt;
#[path = "../../../nonos-apple-stage1/src/kernel_tree_write.rs"]
pub mod kernel_tree_write;
#[path = "../../../nonos-apple-stage1/src/machine.rs"]
pub mod machine;
#[path = "../../../nonos-apple-stage1/src/mmu.rs"]
pub mod mmu;
#[path = "../../../nonos-apple-stage1/src/normal_ram.rs"]
pub mod normal_ram;
#[path = "../../../src/arch/aarch64/apple/pad_firmware.rs"]
pub mod pad_firmware;
#[path = "../../../nonos-apple-stage1/src/ram_map.rs"]
pub mod ram_map;
#[path = "../../../nonos-apple-stage1/src/relocate.rs"]
pub mod relocate;
#[path = "../../../nonos-apple-stage1/src/slots.rs"]
pub mod slots;
#[path = "../../../nonos-apple-stage1/src/slots_write.rs"]
pub mod slots_write;
#[path = "../../../nonos-apple-stage1/src/stage/split_plan.rs"]
pub mod split_plan;
#[path = "../../../nonos-apple-stage1/src/spmi_read.rs"]
pub mod spmi_read;
#[path = "../../../nonos-apple-stage1/src/start.rs"]
pub mod start;
#[path = "../../../nonos-apple-stage1/src/wall_clock.rs"]
pub mod wall_clock;
// The boot of the kernel log font, at the path the stage gives it (src/sys.rs).
pub mod sys;

// The loader image format and signed message, as the stage mounts them.
#[path = "../../../nonos-bootloader/src/image_format/mod.rs"]
pub mod image_format;
#[path = "../../../nonos-bootloader/src/arch/aarch64/cpu/image_header.rs"]
pub mod image_header;
#[path = "../../../nonos-bootloader/src/loader/core/exec/image_rules.rs"]
pub mod image_rules;
#[path = "../../../nonos-bootloader/src/kernel_verify/signature_message.rs"]
pub mod signature_message;

#[path = "../../../src/memory/iommu/reserved/range.rs"]
pub mod reserved_range;

#[cfg(test)]
mod kernel_ram;

// The parser of the kernel, at the path the kernel gives it: its visibility
// names `crate::arch::fdt` (src/arch.rs).
pub mod arch;
pub mod memory;

/// Files of macOS made for the tests of the installer.
#[cfg(any(test, feature = "fixture"))]
#[path = "../../../tools/nonos-install-mac/src/tests/firmware_made.rs"]
pub mod firmware_made;
#[cfg(any(test, feature = "fixture"))]
pub mod fixture;
#[cfg(test)]
mod tests;

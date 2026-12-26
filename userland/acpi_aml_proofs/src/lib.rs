// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the ACPI AML resource extractor. A directory tree mirroring
//! the kernel's module path lets the included files' absolute `crate::` paths
//! resolve unchanged. The firmware-facing `enumerate` and `tables` modules are
//! omitted; the pure parsers they drive are what these proofs pin.

extern crate alloc;

pub mod arch;

// The SDT entry-count helper is pure, so it is included flat rather than through
// the mirrored module tree.
#[path = "../../../src/arch/x86_64/acpi/tables/sdt/entry_count.rs"]
pub mod sdt_entry_count;

// The FACS head check is pure, so it is included flat too.
#[cfg(test)]
#[path = "../../../src/arch/x86_64/acpi/facs_head.rs"]
pub mod facs_head;

#[cfg(test)]
mod aml_block_len_tests;
#[cfg(test)]
mod bus_fake;
#[cfg(test)]
mod controller_crs_tests;
#[cfg(test)]
mod crs_field_tests;
#[cfg(test)]
mod crs_tests;
#[cfg(test)]
mod crs_walk_tests;
#[cfg(test)]
mod dsm_aml;
#[cfg(test)]
mod dsm_gen;
#[cfg(test)]
mod dsm_sweep_tests;
#[cfg(test)]
mod entry_count_tests;
#[cfg(test)]
mod facs_head_tests;
#[cfg(test)]
mod fadt_field_tests;
#[cfg(test)]
mod fadt_fixture;
#[cfg(test)]
mod fadt_tests;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod gas_tests;
#[cfg(test)]
mod hid_id_tests;
#[cfg(test)]
mod i2c_aml;
#[cfg(test)]
mod i2c_firmware_ids_tests;
#[cfg(test)]
mod i2c_hid_enum_tests;
#[cfg(test)]
mod i2c_host_tests;
#[cfg(test)]
mod i2c_id_tests;
#[cfg(test)]
mod i2c_name_tests;
#[cfg(test)]
mod i2c_platform_tests;
#[cfg(test)]
mod i2c_resource_tests;
#[cfg(test)]
mod i2c_scope_tests;
#[cfg(test)]
mod madt_cpu_tests;
#[cfg(test)]
mod pci_host_enum_tests;
#[cfg(test)]
mod power_button_arm_model;
#[cfg(test)]
mod power_button_arm_tests;
#[cfg(test)]
mod power_button_tests;
#[cfg(test)]
mod power_button_words_tests;
#[cfg(test)]
mod power_devices_tests;
#[cfg(test)]
mod reset_tests;
#[cfg(test)]
mod scan_tests;
#[cfg(test)]
mod sleep_obj_tests;
#[cfg(test)]
mod sleep_pkg_tests;
#[cfg(test)]
mod sleep_tests;
#[cfg(test)]
mod thermal_passive_fixture_tests;
#[cfg(test)]
mod thermal_zones_tests;

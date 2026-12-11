// NONOS Operating System (AGPL-3.0-or-later)
//! The pure table decoders of the kernel, each mounted from the file the kernel
//! builds. They are flat siblings here as in kernel_proofs, so each its
//! `super::` imports find the file they name.

#[path = "../../../../src/arch/x86_64/acpi/hw/gas.rs"]
pub mod gas;
#[path = "../../../../src/arch/x86_64/acpi/hw/fadt_decode.rs"]
pub mod fadt_decode;
#[path = "../../../../src/arch/x86_64/acpi/parser/madt/walk.rs"]
pub mod madt_walk;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/mcfg_decode.rs"]
pub mod mcfg_decode;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/ivrs_walk.rs"]
pub mod ivrs_walk;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/ivhd_entry.rs"]
pub mod ivhd_entry;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/ivhd_kind.rs"]
pub mod ivhd_kind;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/ivhd_scope.rs"]
pub mod ivhd_scope;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/ivhd_special.rs"]
pub mod ivhd_special;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/ivhd_alias.rs"]
pub mod ivhd_alias;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/acpi_path.rs"]
pub mod acpi_path;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_scope.rs"]
pub mod dmar_scope;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_scope_walk.rs"]
pub mod dmar_scope_walk;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_parse.rs"]
pub mod dmar_parse;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_rmrr.rs"]
pub mod dmar_rmrr;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_andd.rs"]
pub mod dmar_andd;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_walk.rs"]
pub mod dmar_walk;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_namespace_scope.rs"]
pub mod dmar_namespace_scope;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_namespace_walk.rs"]
pub mod dmar_namespace_walk;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_cover.rs"]
pub mod dmar_cover;
#[path = "../../../../src/arch/x86_64/acpi/parser/other/dmar_translated.rs"]
pub mod dmar_translated;

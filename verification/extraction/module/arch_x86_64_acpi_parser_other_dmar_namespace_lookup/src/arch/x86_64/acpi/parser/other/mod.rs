// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/parser/other/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/acpi_path.rs"]
pub mod acpi_path;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_andd.rs"]
pub mod dmar_andd;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_cover.rs"]
pub mod dmar_cover;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_namespace_lookup.rs"]
pub mod dmar_namespace_lookup;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_namespace_scope.rs"]
pub mod dmar_namespace_scope;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_namespace_store.rs"]
pub mod dmar_namespace_store;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_namespace_walk.rs"]
pub mod dmar_namespace_walk;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_parse.rs"]
pub mod dmar_parse;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_scope.rs"]
pub mod dmar_scope;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_scope_walk.rs"]
pub mod dmar_scope_walk;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_translated.rs"]
pub mod dmar_translated;

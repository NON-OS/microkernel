// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/parser/other/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_cover.rs"]
pub mod dmar_cover;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_ioapic.rs"]
pub mod dmar_ioapic;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_ioapic_source.rs"]
pub mod dmar_ioapic_source;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_parse.rs"]
pub mod dmar_parse;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_scope.rs"]
pub mod dmar_scope;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_scope_walk.rs"]
pub mod dmar_scope_walk;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/other/dmar_translated.rs"]
pub mod dmar_translated;

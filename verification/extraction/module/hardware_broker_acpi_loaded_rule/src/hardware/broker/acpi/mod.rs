// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/acpi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/acpi/loaded_rule.rs"]
pub mod loaded_rule;

#[path = "../../../../../../../../src/hardware/broker/acpi/table_measure.rs"]
pub mod table_measure;

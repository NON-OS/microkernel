// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/acpi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/acpi/first_pass_rule.rs"]
pub mod first_pass_rule;

#[path = "../../../../../../../../src/hardware/broker/acpi/same_group.rs"]
pub mod same_group;

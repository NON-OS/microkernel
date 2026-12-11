// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/acpi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/acpi/cpu_layout.rs"]
pub mod cpu_layout;

#[path = "../../../../../../../../src/hardware/broker/acpi/cpu_record.rs"]
pub mod cpu_record;

#[path = "../../../../../../../../src/hardware/broker/acpi/cpu_store.rs"]
pub mod cpu_store;

#[path = "../../../../../../../../src/hardware/broker/acpi/lpi_record.rs"]
pub mod lpi_record;

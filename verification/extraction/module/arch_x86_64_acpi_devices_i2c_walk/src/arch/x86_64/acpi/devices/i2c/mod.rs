// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/devices/i2c/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/devices/i2c/names.rs"]
pub mod names;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/devices/i2c/package.rs"]
pub mod package;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/devices/i2c/walk.rs"]
pub mod walk;

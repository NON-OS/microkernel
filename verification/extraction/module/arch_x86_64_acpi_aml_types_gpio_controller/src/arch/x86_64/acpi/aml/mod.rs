// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/aml/` this crate reaches, each included by #[path].

pub mod types;

pub use types::{GpioController, GPIO_MAX_WINDOWS};

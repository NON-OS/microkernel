// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/aml/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/aml/types/gpio_controller.rs"]
pub mod gpio_controller;

pub use gpio_controller::{GpioController, GPIO_MAX_WINDOWS};

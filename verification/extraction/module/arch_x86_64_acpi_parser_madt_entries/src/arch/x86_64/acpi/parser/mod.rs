// NONOS Operating System (AGPL-3.0-or-later)

pub mod madt;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/parser/state.rs"]
pub mod state;

pub use state::is_initialized;

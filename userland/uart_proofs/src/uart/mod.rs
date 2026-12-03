// NONOS Operating System (AGPL-3.0-or-later)
// The kernel keeps these `pub(crate)`, so only the tests reach them.
#[cfg(test)]
#[path = "../../../../src/arch/fdt/find/uart/compatible.rs"]
pub mod compatible;
#[cfg(test)]
#[path = "../../../../src/arch/aarch64/uart/divisor.rs"]
pub mod divisor;
#[cfg(test)]
#[path = "../../../../src/arch/fdt/find/uart/kind.rs"]
pub mod kind;
#[cfg(test)]
#[path = "../../../../src/arch/aarch64/uart/samsung_status.rs"]
pub mod samsung_status;
#[cfg(test)]
mod samsung_tests;

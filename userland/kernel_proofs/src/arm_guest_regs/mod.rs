// NONOS Operating System (AGPL-3.0-or-later)
//! The register file of an aarch64 guest as a supervisor reads and writes it,
//! from the source of the kernel: the arm64 `struct sigcontext` order and the
//! checks a context passes before a guest resumes on it.
#[path = "../../../../src/arch/aarch64/context/types.rs"]
#[allow(dead_code)]
mod types;
pub use types::SavedUser;
#[path = "../../../../src/arch/aarch64/guest/regs.rs"]
pub mod regs;
#[cfg(test)]
mod tests;

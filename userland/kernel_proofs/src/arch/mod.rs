// NONOS Operating System (AGPL-3.0-or-later)
// The kernel's own gate: on this x86_64 host, as in the kernel there, the
// ACPI broker's writers are compiled and these proofs hold them.
#[cfg(test)]
#[path = "../../../../src/arch/acpi_capsule/gate.rs"]
mod acpi_gate;
#[cfg(test)]
mod acpi_gate_tests;
#[cfg(test)]
pub(crate) use acpi_gate::{acpi_only, msi_only};
#[cfg(test)]
pub mod fdt;
pub mod paging;
/// The user context of x86_64 as `arch::context` names it, for the guest
/// register checks (src/arch/x86_64/context/aliases.rs).
#[cfg(test)]
pub mod context {
    pub use crate::process::userspace::frames::UserContext as SavedUser;
}
/// The broker vector pool of x86_64, as `arch::interrupt::broker` names it.
#[cfg(test)]
#[path = "../../../../src/arch/x86_64/interrupt/broker/vectors.rs"]
pub mod broker_vectors;
#[cfg(test)]
pub mod interrupt {
    pub use super::broker_vectors as broker;
}
#[cfg(test)]
mod aarch64_signal_regs_tests;
#[cfg(test)]
pub(crate) mod trap_tests;
#[cfg(test)]
pub mod x86_64;

/// `f` at once: no CPU here takes an interrupt a mounted file must hold off.
#[cfg(test)]
pub fn run_without_interrupts<R>(f: impl FnOnce() -> R) -> R {
    f()
}

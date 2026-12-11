// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/interrupt/ioapic/ops_route/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/interrupt/ioapic/ops_route/compat.rs"]
pub mod compat;

pub use compat::compat_allowed;

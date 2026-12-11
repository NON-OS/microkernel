// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/interrupt/` this crate reaches, each included by #[path].

pub mod ioapic;

pub use ioapic::{IoApicError, IoApicResult};

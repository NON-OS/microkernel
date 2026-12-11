// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/interrupt/ioapic/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/interrupt/ioapic/error.rs"]
pub mod error;

pub mod ops_route;

pub use error::{IoApicError, IoApicResult};

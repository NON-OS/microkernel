// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/interrupt/ioapic/error.rs"]
pub mod error;

pub mod ops_route;

pub use error::{IoApicError, IoApicResult};

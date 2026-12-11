// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/irq/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/irq/errors.rs"]
pub mod errors;

pub use errors::{IrqBindError, IrqError, IrqPollResult};

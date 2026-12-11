// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/irq/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/irq/errors.rs"]
pub mod errors;

#[path = "../../../../../../../../src/hardware/broker/irq/types.rs"]
pub mod types;

pub mod validate;

pub use errors::{IrqBindError, IrqError, IrqPollResult};
pub use types::{IrqBindRequest, IrqBindResult, BIND_MSI, BIND_MSIX, FLAGS_KNOWN};

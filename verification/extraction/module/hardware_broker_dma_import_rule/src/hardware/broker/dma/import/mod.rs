// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/dma/import/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/hardware/broker/dma/import/rule.rs"]
pub mod rule;

pub use rule::{ImportError, ImportResult};

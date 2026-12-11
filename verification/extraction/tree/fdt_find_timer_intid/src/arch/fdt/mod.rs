// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/fdt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/arch/fdt/endian.rs"]
pub mod endian;

#[path = "../../../../../../../src/arch/fdt/error.rs"]
pub mod error;

pub mod irq;

pub use error::FdtError;

// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/dma/pool/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/hardware/broker/dma/pool/bitmap.rs"]
pub mod bitmap;

#[path = "../../../../../../../../../src/hardware/broker/dma/pool/run_taken.rs"]
pub mod run_taken;

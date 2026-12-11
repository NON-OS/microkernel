// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/virtio_blk_capsule/` this crate reaches, each included by #[path].

pub mod client;

#[path = "../../../../../../../src/hardware/virtio_blk_capsule/error.rs"]
pub mod error;

pub use error::DriverBlkError;

// NONOS Operating System (AGPL-3.0-or-later)

pub mod client;

#[path = "../../../../../../../src/hardware/virtio_blk_capsule/error.rs"]
pub mod error;

pub use error::DriverBlkError;

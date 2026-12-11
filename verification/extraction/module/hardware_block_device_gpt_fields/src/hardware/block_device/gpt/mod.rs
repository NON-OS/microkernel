// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/block_device/gpt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/block_device/gpt/array.rs"]
pub mod array;

#[path = "../../../../../../../../src/hardware/block_device/gpt/fields.rs"]
pub mod fields;

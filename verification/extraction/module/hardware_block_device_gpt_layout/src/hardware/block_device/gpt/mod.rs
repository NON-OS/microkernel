// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/block_device/gpt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/block_device/gpt/array.rs"]
pub mod array;

#[path = "../../../../../../../../src/hardware/block_device/gpt/bytes.rs"]
pub mod bytes;

#[path = "../../../../../../../../src/hardware/block_device/gpt/choose.rs"]
pub mod choose;

#[path = "../../../../../../../../src/hardware/block_device/gpt/crc32.rs"]
pub mod crc32;

#[path = "../../../../../../../../src/hardware/block_device/gpt/entry.rs"]
pub mod entry;

#[path = "../../../../../../../../src/hardware/block_device/gpt/fields.rs"]
pub mod fields;

#[path = "../../../../../../../../src/hardware/block_device/gpt/fixed.rs"]
pub mod fixed;

#[path = "../../../../../../../../src/hardware/block_device/gpt/header.rs"]
pub mod header;

#[path = "../../../../../../../../src/hardware/block_device/gpt/layout.rs"]
pub mod layout;

#[path = "../../../../../../../../src/hardware/block_device/gpt/mbr.rs"]
pub mod mbr;

#[path = "../../../../../../../../src/hardware/block_device/gpt/places.rs"]
pub mod places;

#[path = "../../../../../../../../src/hardware/block_device/gpt/table.rs"]
pub mod table;

#[path = "../../../../../../../../src/hardware/block_device/gpt/which.rs"]
pub mod which;

pub(crate) use choose::Held;
pub(crate) use fixed::FIXED;
pub(crate) use layout::{layout, Layout, Shown};
pub(crate) use places::holds;
pub use places::{Extent, Places};

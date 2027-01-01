// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The GPT reader, every file mounted as shipped but `window.rs`, with the names the kernel module re-exports.

#[path = "../../../../../../src/hardware/block_device/gpt/array.rs"]
pub(crate) mod array;
#[path = "../../../../../../src/hardware/block_device/gpt/blocks.rs"]
pub(crate) mod blocks;
#[path = "../../../../../../src/hardware/block_device/gpt/boot.rs"]
pub(crate) mod boot;
#[path = "../../../../../../src/hardware/block_device/gpt/bytes.rs"]
pub(crate) mod bytes;
#[path = "../../../../../../src/hardware/block_device/gpt/choose.rs"]
pub(crate) mod choose;
#[path = "../../../../../../src/hardware/block_device/gpt/crc32.rs"]
pub(crate) mod crc32;
#[path = "../../../../../../src/hardware/block_device/gpt/entry.rs"]
pub(crate) mod entry;
#[path = "../../../../../../src/hardware/block_device/gpt/fields.rs"]
pub(crate) mod fields;
#[path = "../../../../../../src/hardware/block_device/gpt/fixed.rs"]
pub(crate) mod fixed;
#[path = "../../../../../../src/hardware/block_device/gpt/header.rs"]
pub(crate) mod header;
#[path = "../../../../../../src/hardware/block_device/gpt/layout.rs"]
pub(crate) mod layout;
#[path = "../../../../../../src/hardware/block_device/gpt/mbr.rs"]
pub(crate) mod mbr;
#[path = "../../../../../../src/hardware/block_device/gpt/places.rs"]
pub(crate) mod places;
#[path = "../../../../../../src/hardware/block_device/gpt/read.rs"]
pub(crate) mod read;
#[path = "../../../../../../src/hardware/block_device/gpt/table.rs"]
pub(crate) mod table;
#[path = "../../../../../../src/hardware/block_device/gpt/tools.rs"]
pub(crate) mod tools;
#[path = "../../../../../../src/hardware/block_device/gpt/which.rs"]
pub(crate) mod which;

pub(crate) use boot::Booted;
pub(crate) use choose::{choose, Held, Table};
pub(crate) use fixed::FIXED;
pub(crate) use layout::{layout, Layout, Shown};
pub(crate) use places::{holds, Extent, Places};
pub(crate) use read::table;
pub(crate) use tools::tools;

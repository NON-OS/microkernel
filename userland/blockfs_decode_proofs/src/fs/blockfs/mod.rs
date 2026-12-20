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

//! The BlockFS files the superblock and node codecs read, mounted as
//! shipped, beside a stand-in error type.

#[path = "../../../../../src/fs/blockfs/constants.rs"]
pub(crate) mod constants;
#[path = "../../../../../src/fs/blockfs/deserialize.rs"]
pub(crate) mod deserialize;
#[path = "../../../../../src/fs/blockfs/deserialize_node.rs"]
pub(crate) mod deserialize_node;
#[path = "../../../../../src/fs/blockfs/digest.rs"]
mod digest;
mod error;
#[path = "../../../../../src/fs/blockfs/node_types.rs"]
mod node_types;
#[path = "../../../../../src/fs/blockfs/read_u16.rs"]
mod read_u16;
#[path = "../../../../../src/fs/blockfs/read_u32.rs"]
mod read_u32;
#[path = "../../../../../src/fs/blockfs/read_u64.rs"]
mod read_u64;
#[path = "../../../../../src/fs/blockfs/serialize.rs"]
pub(crate) mod serialize;
#[path = "../../../../../src/fs/blockfs/serialize_node.rs"]
pub(crate) mod serialize_node;
#[path = "../../../../../src/fs/blockfs/types.rs"]
mod types;
#[path = "../../../../../src/fs/blockfs/write_u16.rs"]
mod write_u16;
#[path = "../../../../../src/fs/blockfs/write_u32.rs"]
mod write_u32;
#[path = "../../../../../src/fs/blockfs/write_u64.rs"]
mod write_u64;

pub use error::BlockFsError;
pub use node_types::BlockFsNode;
pub use types::{BlockFsMount, BlockFsSuperblock};

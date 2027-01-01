// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A file made whole before it has a name: `new_file` writes a node no
//! directory holds, and `link_path` puts it under its path once it is filled.

use super::alloc_block::alloc_block;
use super::child_node::child_node;
use super::commit::commit;
use super::dir_link::link;
use super::read_node::read_node;
use super::resolve::resolve;
use super::split_parent::split_parent;
use super::write_node::write_node;
use super::{BlockFsError, BlockFsMount, MODE_FILE};

/// An empty file under no name: its node block. Cut before it is linked, its
/// blocks are ones a reclaim takes back.
pub fn new_file(key: &[u8; 32], mount: &mut BlockFsMount) -> Result<u64, BlockFsError> {
    let lba = alloc_block(mount)?;
    commit(key, mount)?;
    write_node(key, lba, &child_node(mount.superblock.generation, MODE_FILE))?;
    Ok(lba)
}

/// Put the node at `lba` under `path`, which must be free.
pub fn link_path(
    key: &[u8; 32],
    mount: &mut BlockFsMount,
    path: &[u8],
    lba: u64,
) -> Result<(), BlockFsError> {
    let (parent, name) = split_parent(path)?;
    let parent_lba = resolve(key, mount, parent)?;
    let mut parent_node = read_node(key, parent_lba)?;
    link(key, mount, parent_lba, &mut parent_node, name, lba)
}

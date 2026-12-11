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

//! `create_path`: splits a path into parent and name, resolves the parent
//! and creates the child node in it.

use super::create::create;
use super::read_node::read_node;
use super::resolve::resolve;
use super::split_parent::split_parent;
use super::{BlockFsError, BlockFsMount};

pub fn create_path(
    key: &[u8; 32],
    mount: &mut BlockFsMount,
    path: &[u8],
    mode: u16,
) -> Result<u64, BlockFsError> {
    let (parent, name) = split_parent(path)?;
    let parent_lba = resolve(key, mount, parent)?;
    let mut parent_node = read_node(key, parent_lba)?;
    create(key, mount, parent_lba, &mut parent_node, name, mode)
}

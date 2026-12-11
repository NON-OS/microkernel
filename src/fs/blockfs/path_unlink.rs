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

//! `unlink_path`: resolves the parent directory of a path and unlinks the name
//! from it.

use super::dir_unlink::unlink;
use super::read_node::read_node;
use super::resolve::resolve;
use super::split_parent::split_parent;
use super::{BlockFsError, BlockFsMount};

pub fn unlink_path(key: &[u8; 32], mount: &BlockFsMount, path: &[u8]) -> Result<(), BlockFsError> {
    let (parent, name) = split_parent(path)?;
    let parent_lba = resolve(key, mount, parent)?;
    let mut parent_node = read_node(key, parent_lba)?;
    unlink(key, parent_lba, &mut parent_node, name)
}

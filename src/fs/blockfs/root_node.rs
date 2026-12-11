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

//! `root_node`: the root directory `BlockFsNode`, mode `MODE_DIR | MODE_755`
//! with two links, at the given generation.

use super::constants::{MODE_755, MODE_DIR};
use super::BlockFsNode;

pub fn root_node(generation: u64) -> BlockFsNode {
    BlockFsNode {
        generation,
        mode: MODE_DIR | MODE_755,
        uid: 0,
        gid: 0,
        links: 2,
        size: 0,
        blocks: 1,
        ctime: 0,
        mtime: 0,
        atime: 0,
        first_record_lba: 0,
        digest: [0u8; 32],
    }
}

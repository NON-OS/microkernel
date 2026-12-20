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

//! The whole tree read back through BlockFS: every name, every directory,
//! the bytes of every file.

use std::collections::BTreeMap;

use super::plan::State;
use super::volume::KEY;
use crate::fs::blockfs::{self, BlockFsError, BlockFsMount, BlockFsNode, MODE_DIR};

/// Larger than any file a workload writes; a node naming more is wrong.
const MOST: u64 = 1 << 20;

pub fn read_tree(mount: &BlockFsMount) -> Result<State, BlockFsError> {
    let mut out = BTreeMap::new();
    let root = blockfs::read_root(&KEY, mount)?;
    walk(&root, b"", &mut out, 0)?;
    Ok(out)
}

fn walk(dir: &BlockFsNode, at: &[u8], out: &mut State, depth: u32) -> Result<(), BlockFsError> {
    if depth > 8 {
        return Err(BlockFsError::InvalidRecord);
    }
    for e in blockfs::list(&KEY, dir)? {
        let path = [at, b"/", &e.name].concat();
        let node = blockfs::read_node(&KEY, e.node_lba)?;
        if node.mode & MODE_DIR != 0 {
            out.insert(path.clone(), None);
            walk(&node, &path, out, depth + 1)?;
            continue;
        }
        if node.size > MOST {
            return Err(BlockFsError::InvalidRecord);
        }
        let mut buf = vec![0u8; node.size as usize];
        let n = blockfs::read_file(&KEY, &node, &mut buf)?;
        buf.truncate(n);
        out.insert(path, Some(buf));
    }
    Ok(())
}

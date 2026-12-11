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

//! The task graph hashes a receipt names (abi/task_graph.md section 3, as
//! nonos_receipt_check computes them): over each file in path byte order,
//! a big-endian u16 path length, the path and BLAKE3 of the file, behind a
//! domain. The tree hash names the sources of an app; the seal root names the
//! tests sealed with them. None when a path is longer than a u16 says.

use alloc::vec::Vec;

pub const SEAL_DOMAIN: &[u8] = b"NONOS.taskgraph.seal.v1";
pub const TREE_DOMAIN: &[u8] = b"NONOS.taskgraph.tree.v1";

/// The domain hash over `files`, each a path and its bytes, in path byte
/// order whatever order they come in.
pub fn over(domain: &[u8], files: &[(&str, &[u8])]) -> Option<[u8; 32]> {
    let mut sorted: Vec<&(&str, &[u8])> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut h = blake3::Hasher::new();
    h.update(domain);
    for (path, bytes) in sorted {
        let len = u16::try_from(path.len()).ok()?;
        h.update(&len.to_be_bytes());
        h.update(path.as_bytes());
        h.update(blake3::hash(bytes).as_bytes());
    }
    Some(*h.finalize().as_bytes())
}

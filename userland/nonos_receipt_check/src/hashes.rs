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
//! The hashes the steps recompute from the files of a bundle, as the task graph
//! defines them (abi/task_graph.md §3, big-endian lengths):
//!
//!   seal root = BLAKE3("NONOS.taskgraph.seal.v1" | for each seal in path
//!               byte order: u16 path length | path | BLAKE3(file))
//!   tree hash = BLAKE3("NONOS.taskgraph.tree.v1" | for each file in path
//!               byte order: u16 path length | path | BLAKE3(file))
//!
//! None when a path is longer than a u16 can say.

use alloc::vec::Vec;

use nonos_receipt::File;

pub const SEAL_DOMAIN: &[u8] = b"NONOS.taskgraph.seal.v1";
pub const TREE_DOMAIN: &[u8] = b"NONOS.taskgraph.tree.v1";

pub fn blake3(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
}

/// The hash of the domain over `files`, taken in path byte order whatever order
/// they come in.
pub fn over(domain: &[u8], files: &[File]) -> Option<[u8; 32]> {
    let mut sorted: Vec<&File> = files.iter().collect();
    sorted.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    let mut h = blake3::Hasher::new();
    h.update(domain);
    for f in sorted {
        let len = u16::try_from(f.path.len()).ok()?;
        h.update(&len.to_be_bytes());
        h.update(f.path.as_bytes());
        h.update(&blake3(&f.bytes));
    }
    Some(*h.finalize().as_bytes())
}

pub fn seal_root(tests: &[File]) -> Option<[u8; 32]> {
    over(SEAL_DOMAIN, tests)
}

pub fn tree_hash(files: &[File]) -> Option<[u8; 32]> {
    over(TREE_DOMAIN, files)
}

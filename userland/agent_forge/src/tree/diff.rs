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

//! What an attempt changed: each path whose bytes differ, and one hash for
//! the whole change that the loop guard compares.

use agent_graph::hash::{digest, file};

use super::snapshot::Tree;

const DIFF_CONTEXT: &[u8] = b"NONOS.forge.diff.v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub before: Option<Vec<u8>>,
    pub after: Option<Vec<u8>>,
}

/// Every path added, removed or changed from `a` to `b`, in path order.
pub fn changes(a: &Tree, b: &Tree) -> Vec<Change> {
    let mut paths: Vec<&String> = a.files.keys().chain(b.files.keys()).collect();
    paths.sort();
    paths.dedup();
    paths
        .into_iter()
        .filter(|p| a.files.get(*p) != b.files.get(*p))
        .map(|p| Change {
            path: p.clone(),
            before: a.files.get(p).cloned(),
            after: b.files.get(p).cloned(),
        })
        .collect()
}

/// BLAKE3 of each changed path and what it became (a removed file is 33
/// zero bytes), so two attempts that made one change have one diff hash.
pub fn diff_hash(changes: &[Change]) -> [u8; 32] {
    let mut parts: Vec<Vec<u8>> = vec![DIFF_CONTEXT.to_vec()];
    for c in changes {
        parts.push((c.path.len() as u16).to_be_bytes().to_vec());
        parts.push(c.path.as_bytes().to_vec());
        match &c.after {
            Some(bytes) => {
                parts.push(vec![1]);
                parts.push(file(bytes).to_vec());
            }
            None => parts.push(vec![0; 33]),
        }
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    digest(&refs)
}

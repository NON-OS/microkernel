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

//! The hashes of section 3: each is BLAKE3 over a context string and then
//! the bytes it names, so no two kinds of thing can share a name.

use alloc::vec::Vec;

use crate::graph::Seal;

pub const SEAL_CONTEXT: &[u8] = b"NONOS.taskgraph.seal.v1";
pub const GRAPH_CONTEXT: &[u8] = b"NONOS.taskgraph.graph.v1";
pub const TREE_CONTEXT: &[u8] = b"NONOS.taskgraph.tree.v1";
pub const EVENT_CONTEXT: &[u8] = b"NONOS.taskgraph.event.v1";

/// BLAKE3 of the parts, one after another.
pub fn digest(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    parts.iter().for_each(|p| {
        h.update(p);
    });
    *h.finalize().as_bytes()
}

/// BLAKE3 of the bytes of a file: what `seal` lines and tree entries carry.
pub fn file(bytes: &[u8]) -> [u8; 32] {
    digest(&[bytes])
}

/// A list of paths and their file hashes under `context`, in path byte order
/// whatever order they are given in.
pub fn listing(context: &[u8], entries: &[(&[u8], [u8; 32])]) -> [u8; 32] {
    let mut sorted: Vec<&(&[u8], [u8; 32])> = entries.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    let mut h = blake3::Hasher::new();
    h.update(context);
    for (path, hash) in sorted {
        // A path is at most MAX_PATH bytes, which a u16 always holds.
        h.update(&(path.len() as u16).to_be_bytes());
        h.update(path);
        h.update(hash);
    }
    *h.finalize().as_bytes()
}

/// What the approver approves: exactly the bytes of these tests.
pub fn seal_root(seals: &[Seal]) -> [u8; 32] {
    let entries: Vec<(&[u8], [u8; 32])> =
        seals.iter().map(|s| (s.path.as_slice(), s.hash)).collect();
    listing(SEAL_CONTEXT, &entries)
}

/// The state of a worktree: each regular file path and the hash of its bytes.
pub fn tree(files: &[(&[u8], [u8; 32])]) -> [u8; 32] {
    listing(TREE_CONTEXT, files)
}

/// Lower-case hex of a hash.
pub fn hex(hash: &[u8; 32]) -> [u8; 64] {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; 64];
    for (i, b) in hash.iter().enumerate() {
        out[2 * i] = DIGITS[usize::from(b >> 4)];
        out[2 * i + 1] = DIGITS[usize::from(b & 15)];
    }
    out
}

/// A hash from exactly 64 lower-case hex digits.
pub fn unhex(text: &[u8]) -> Option<[u8; 32]> {
    fn digit(c: u8) -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            _ => None,
        }
    }
    if text.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, pair) in text.chunks(2).enumerate() {
        out[i] = digit(pair[0])? << 4 | digit(pair[1])?;
    }
    Some(out)
}

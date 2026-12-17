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

//! SSZ roots as the beacon chain takes them: SHA-256 over 32-byte chunks,
//! a uint64 little-endian in its own chunk, and a branch walked from a
//! generalized index up to a root.

use alloc::vec::Vec;

use sha2::{Digest, Sha256};

pub fn pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(left);
    h.update(right);
    h.finalize().into()
}

/// The root of `leaves`, whose count is a power of two.
pub fn merkle(mut layer: Vec<[u8; 32]>) -> [u8; 32] {
    while layer.len() > 1 {
        layer = layer
            .chunks_exact(2)
            .filter_map(|c| match c {
                [left, right] => Some(pair(left, right)),
                _ => None,
            })
            .collect();
    }
    layer.first().copied().unwrap_or([0; 32])
}

pub fn u64_leaf(n: u64) -> [u8; 32] {
    let mut leaf = [0; 32];
    if let Some(head) = leaf.get_mut(..8) {
        head.copy_from_slice(&n.to_le_bytes());
    }
    leaf
}

/// The root of `bytes` packed into `chunks` chunks, zero padded; `chunks`
/// is a power of two that holds them.
pub fn bytes_root(bytes: &[u8], chunks: usize) -> [u8; 32] {
    let mut layer = Vec::with_capacity(chunks);
    for part in bytes.chunks(32) {
        let mut chunk = [0; 32];
        if let Some(head) = chunk.get_mut(..part.len()) {
            head.copy_from_slice(part);
        }
        layer.push(chunk);
    }
    layer.resize(chunks, [0; 32]);
    merkle(layer)
}

/// Whether `leaf` at generalized index `gindex` reaches `root` through
/// `nodes`, the sibling at each level from the leaf up.
pub fn branch(leaf: [u8; 32], nodes: &[[u8; 32]], gindex: u64, root: &[u8; 32]) -> bool {
    let (mut at, mut node) = (gindex, leaf);
    for sibling in nodes {
        node = if at & 1 == 1 { pair(sibling, &node) } else { pair(&node, sibling) };
        at >>= 1;
    }
    at == 1 && node == *root
}

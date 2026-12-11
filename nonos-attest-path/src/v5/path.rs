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

//! The layout: MAGIC_V5, the depth byte (always 8), eight siblings of four
//! canonical little-endian words from the leaf up, then one byte that is the
//! slot, bit k telling whether the node at level k is the right child.
//! Nothing may follow. The slot is also bound into the leaf (lane 6 holds
//! slot + 1, so no v5 leaf equals a slot-free v1 one), so a
//! leaf enrolled at one slot folds to the root at that slot alone.
//!
//! A gate never takes a leaf value: it rebuilds the leaf from the context of
//! what it is about to run, a permutation of [NONOSLV3, d0, d1, d2, d3, kind,
//! slot + 1, 0], where a node is a permutation of two free digests. With the
//! depth fixed, no node of the tree can stand in for a leaf.

use crate::leaf::{context_digest, Kind, LEAF_DOMAIN};
use crate::params::{Digest, RATE, WIDTH};
use crate::poseidon::Poseidon;
use crate::trailer::{bytes_to_digest, digest_to_bytes};
use crate::Fp;

pub const MAGIC_V5: [u8; 8] = *b"NZKPATH2";
/// Every tree a v5 trailer opens: 256 slots.
pub const DEPTH_V5: usize = 8;
/// Magic, depth byte, siblings, slot byte.
pub const LEN_V5: usize = 8 + 1 + DEPTH_V5 * 32 + 1;

/// The leaf of `ctx` as `kind`, enrolled at `slot`.
pub fn leaf_at(h: &Poseidon, kind: Kind, ctx: &[u8], slot: u8) -> Option<Digest> {
    let digest = context_digest(ctx)?;
    let mut state = [Fp::ZERO; WIDTH];
    state[0] = Fp::from_u64(LEAF_DOMAIN);
    for (lane, word) in state[1..=RATE].iter_mut().zip(digest.chunks_exact(8)) {
        let mut w = [0u8; 8];
        w.copy_from_slice(word);
        *lane = Fp::from_u64(u64::from_le_bytes(w));
    }
    state[RATE + 1] = Fp::from_u64(kind as u64);
    // slot + 1, never 0: the slot-free leaf of v1 has 0 in this word, so no
    // v5 leaf, slot 0 included, equals one.
    state[RATE + 2] = Fp::from_u64(slot as u64 + 1);
    let out = h.permute(state);
    let mut d = [Fp::ZERO; RATE];
    d.copy_from_slice(&out[..RATE]);
    Some(d)
}

/// The slot a well-formed v5 trailer opens, or None for any other bytes.
pub fn slot_of(trailer: &[u8]) -> Option<u8> {
    let ok = trailer.len() == LEN_V5
        && trailer.get(..8)? == MAGIC_V5
        && *trailer.get(8)? as usize == DEPTH_V5;
    if ok {
        trailer.last().copied()
    } else {
        None
    }
}

/*
 * The whole gate. Rebuild the leaf at the slot the trailer names from the
 * kind and the context the caller computed, fold the eight siblings by the
 * slot bits, and compare with the root. A zero root admits nothing and the
 * Pad kind opens nothing. Any malformed byte is a refusal, never a panic.
 */
#[must_use = "an image must not run unless its path folds to the root"]
pub fn verify_v5(root: &[u8; 32], kind: Kind, ctx: &[u8], trailer: &[u8]) -> bool {
    let root_bytes = blake3::Hash::from_bytes(*root);
    if root_bytes == [0u8; 32] {
        return false;
    }
    bytes_to_digest(root).is_some()
        && root_of_v5(kind, ctx, trailer).is_some_and(|folded| root_bytes == folded)
}

/// Fold a native path to a root. Refuse padding, malformed bytes or a context
/// without a leaf. The caller must match the root against its trust anchor.
pub fn root_of_v5(kind: Kind, ctx: &[u8], trailer: &[u8]) -> Option<[u8; 32]> {
    if kind == Kind::Pad {
        return None;
    }
    let slot = slot_of(trailer)?;
    let h = Poseidon::new();
    let mut node = leaf_at(&h, kind, ctx, slot)?;
    for k in 0..DEPTH_V5 {
        let sibling = bytes_to_digest(trailer.get(9 + k * 32..9 + k * 32 + 32)?)?;
        node = if (slot >> k) & 1 == 1 {
            h.compress(&sibling, &node)
        } else {
            h.compress(&node, &sibling)
        };
    }
    Some(digest_to_bytes(&node))
}

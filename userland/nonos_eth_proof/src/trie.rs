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

//! A Merkle Patricia proof walked from a root the caller trusts. Each node
//! taken from the proof must hash to the reference its parent holds; a
//! node under 32 bytes sits inline in its parent and is taken from there.
//! The walk ends at the value, or where the proof shows the key absent: an
//! empty branch slot, or a leaf or extension whose path leaves the key.
//! Every node of the proof must be used, so nothing rides along unchecked.

use crate::error::ProofError;
use crate::keccak::{keccak, EMPTY_ROOT};
use crate::nibbles::KEY_NIBBLES;
use crate::node::{branch, short, Next, Step};
use crate::rlp::{list_items, single, Item};

/// A key has 64 nibbles and each hashed node passes at least one, so no
/// honest proof is longer.
pub const MAX_NODES: usize = KEY_NIBBLES + 1;

/// The node of the empty trie: RLP of the empty string.
const EMPTY_NODE: &[u8] = &[0x80];

/// The value at `key` under `root`, or None where the proof shows it absent.
/// `key` is the hashed path: keccak-256 of an address or a storage slot.
pub fn verify<'a>(
    root: &[u8; 32],
    key: &[u8; 32],
    proof: &[&'a [u8]],
) -> Result<Option<&'a [u8]>, ProofError> {
    if proof.len() > MAX_NODES {
        return Err(ProofError::Length);
    }
    // The empty trie holds no key. A node may prove it with no node or with
    // the one node that hashes to EMPTY_ROOT, the empty string 0x80, as
    // anvil and reth answer an account without storage.
    if *root == EMPTY_ROOT && (proof.is_empty() || proof == [EMPTY_NODE]) {
        return Ok(None);
    }
    let (mut next, mut used, mut depth) = (Next::Hash(*root), 0usize, 0usize);
    loop {
        let node: &'a [u8] = match next {
            Next::Hash(h) => {
                let node = *proof.get(used).ok_or(ProofError::Length)?;
                if keccak(node) != h {
                    return Err(ProofError::Hash);
                }
                used = used.checked_add(1).ok_or(ProofError::Length)?;
                node
            }
            Next::Inline(raw) => raw,
        };
        let mut items = [Item::EMPTY; 17];
        let node = single(node)?;
        if !node.list {
            return Err(ProofError::Node);
        }
        let step = match list_items(node.body, &mut items)? {
            17 => branch(&items, key, depth)?,
            2 => short(&items, key, depth)?,
            _ => return Err(ProofError::Node),
        };
        match step {
            Step::Go(to, d) => (next, depth) = (to, d),
            Step::End(value) if used == proof.len() => return Ok(value),
            Step::End(_) => return Err(ProofError::Length),
        }
    }
}

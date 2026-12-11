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

//! A capsule tree, enrolled natively: each leaf bound to its slot, each
//! trailer the v5 path alone (NZKPATH2), checked with the gates' own
//! verify_v5 before it leaves. No proof is made; the gates fold the path.

use nonos_attest_path::{
    digest_to_bytes, encode_v5, leaf_at, pad_leaf, verify_v5, Poseidon, Tree, DEPTH_V5,
};

use crate::context::{DEPTH, LEAVES};
use crate::policy::{Policy, Slot};

pub fn enroll_native(slots: &[Slot], pad_seed: &[u8; 32]) -> Result<Policy, String> {
    if DEPTH != DEPTH_V5 || slots.is_empty() || slots.len() > LEAVES {
        return Err(format!("{} slots at depth {DEPTH}, want 1 to {LEAVES} at 8", slots.len()));
    }
    let h = Poseidon::new();
    let mut leaves: Vec<_> = (0..LEAVES as u32).map(|i| pad_leaf(&h, pad_seed, i)).collect();
    for (i, slot) in slots.iter().enumerate() {
        let (kind, ctx) = slot.context();
        leaves[i] = leaf_at(&h, kind, &ctx, i as u8).ok_or("leaf")?;
    }
    let tree = Tree::commit(&h, &leaves, DEPTH).ok_or("tree")?;
    let root = digest_to_bytes(&tree.root().ok_or("root")?);
    let mut trailers = Vec::with_capacity(slots.len());
    for (i, slot) in slots.iter().enumerate() {
        let t = encode_v5(&tree, i as u8).ok_or_else(|| format!("no trailer for slot {i}"))?;
        let (kind, ctx) = slot.context();
        if !verify_v5(&root, kind, &ctx, &t) {
            return Err(format!("slot {i} failed the gate own fold"));
        }
        trailers.push(t);
    }
    Ok(Policy { root, trailers })
}

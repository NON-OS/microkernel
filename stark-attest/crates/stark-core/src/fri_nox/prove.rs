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

//! The NOX FRI prover, in two steps around the shared transcript: `commit`
//! absorbs the root of each layer and draws its `beta`, absorbs the final layer and
//! grinds; the caller then draws the positions the DEEP checks share, and
//! `open` answers them with one pair and one path per layer.

use super::fold::fold_layer;
use super::types::{pair_leaf, NoxFriQuery, PairOpening};
use crate::field::{Fp, Fp4};
use crate::fri::root_of_unity;
use crate::merkle::MerkleTree;
use crate::nox_transcript::NoxTranscript;
use alloc::vec::Vec;

/// The committed layers, held by the prover until the positions are known.
pub struct Committed {
    pub layers: Vec<Vec<Fp4>>,
    pub trees: Vec<MerkleTree>,
    pub roots: Vec<[u8; 32]>,
    pub final_layer: Vec<Fp4>,
    pub pow_nonce: u64,
}

fn pair_tree(layer: &[Fp4]) -> MerkleTree {
    let half = layer.len() / 2;
    let leaves = crate::par::map_index(half, |i| pair_leaf(layer[i], layer[i + half]));
    MerkleTree::from_leaf_digests(leaves, [0u8; 32])
}

/// Commit `codeword` (evaluations over `shift * <omega>`, a power of two
/// long) down to `2^log_blowup` values, through `t`.
pub fn commit(codeword: &[Fp4], shift: Fp, log_blowup: u32, t: &mut NoxTranscript) -> Committed {
    let log_n = codeword.len().trailing_zeros();
    let n_folds = (log_n - log_blowup) as usize;
    let inv2 = Fp::from_u64(2).inv();
    let (mut omega, mut coset) = (root_of_unity(log_n), shift);
    let mut current = codeword.to_vec();
    let (mut layers, mut trees, mut roots) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..n_folds {
        let tree = pair_tree(&current);
        let root = tree.root();
        t.absorb_digest(&root);
        let beta = t.challenge_fp4();
        let next = fold_layer(&current, beta, coset, omega, inv2);
        layers.push(current);
        trees.push(tree);
        roots.push(root);
        current = next;
        omega = omega.square();
        coset = coset.square();
    }
    for v in &current {
        t.absorb_fp4(*v);
    }
    let pow_nonce = t.grind();
    Committed { layers, trees, roots, final_layer: current, pow_nonce }
}

/// Open every layer at each position: the pair it falls in and the path of that pair.
pub fn open(c: &Committed, positions: &[usize]) -> Vec<NoxFriQuery> {
    positions
        .iter()
        .map(|&q| NoxFriQuery {
            layers: c
                .layers
                .iter()
                .zip(c.trees.iter())
                .map(|(layer, tree)| {
                    let half = layer.len() / 2;
                    let i = q % half;
                    PairOpening { a: layer[i], b: layer[i + half], path: tree.open(i) }
                })
                .collect(),
        })
        .collect()
}

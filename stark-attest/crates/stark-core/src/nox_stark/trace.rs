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

//! Columns as coefficients, extended one coset at a time. Neither the trace
//! nor the composition is ever held over the whole commitment domain: each
//! pass extends the coefficients onto the coset it walks, and a row asked for
//! at one point is evaluated there.

use super::geometry::Geometry;
use crate::field::Fp;
use crate::merkle::{hash_leaf_wide, MerkleTree};
use crate::poly::{intt, lde_from_coeffs};
use alloc::vec::Vec;

/// Row-major trace to each column's coefficients over the trace subgroup.
pub fn coeffs(trace: &[Fp], geo: &Geometry) -> Vec<Vec<Fp>> {
    crate::par::map_index(geo.width, |c| {
        let column: Vec<Fp> = (0..geo.t).map(|i| trace[i * geo.width + c]).collect();
        intt(&column, geo.g)
    })
}

/// Every polynomial over coset `c`: entry `i` is position `c + blowup * i`.
pub fn extend(polys: &[Vec<Fp>], geo: &Geometry, c: usize) -> Vec<Vec<Fp>> {
    let s = geo.coset_shift(c);
    crate::par::map_slice(polys, |cf| lde_from_coeffs(cf, s, geo.g, geo.t))
}

/// The row commitment of `polys`: leaf `j` hashes each of them at position `j`.
pub fn commit(polys: &[Vec<Fp>], geo: &Geometry) -> MerkleTree {
    let mut digests = alloc::vec![[0u8; 32]; geo.n];
    for c in 0..geo.blowup {
        let cols = extend(polys, geo, c);
        let hashed = crate::par::map_index(geo.t, |i| {
            hash_leaf_wide(&cols.iter().map(|col| col[i]).collect::<Vec<Fp>>())
        });
        for (i, h) in hashed.into_iter().enumerate() {
            digests[c + geo.blowup * i] = h;
        }
    }
    MerkleTree::from_leaf_digests(digests, [0u8; 32])
}

/// Each polynomial at the base point `x`, by Horner.
pub fn row_at(polys: &[Vec<Fp>], x: Fp) -> Vec<Fp> {
    polys.iter().map(|cf| cf.iter().rev().fold(Fp::ZERO, |acc, c| acc * x + *c)).collect()
}

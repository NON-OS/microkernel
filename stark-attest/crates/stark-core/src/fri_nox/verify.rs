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

//! The NOX FRI verifier, in the same two steps: `begin` re-derives the betas
//! from the roots, absorbs the final layer and checks the proof-of-work on the
//! shared transcript; `check` takes the positions the caller then drew and
//! verifies each query paths and folds, returning the layer-0 value at each
//! position for the DEEP check to compare. It reads the proof only and never
//! panics on malformed input.

use super::fold::fold_pair;
use super::types::{pair_leaf, NoxFriProof};
use crate::field::{Fp, Fp4};
use crate::fri::root_of_unity;
use crate::merkle::verify_path_digest;
use crate::nox_params::N_QUERIES;
use crate::nox_transcript::NoxTranscript;
use alloc::vec::Vec;

/// The betas, once the transcript has accepted the commitments.
pub struct Begun {
    betas: Vec<Fp4>,
    log_n: u32,
}

/// Absorb the commitments and check the proof-of-work; `None` refuses.
pub fn begin(p: &NoxFriProof, log_n: u32, log_blowup: u32, t: &mut NoxTranscript) -> Option<Begun> {
    let n_folds = log_n.checked_sub(log_blowup)? as usize;
    if t.domain() != 1usize << log_n
        || p.roots.len() != n_folds
        || p.final_layer.len() != 1usize << log_blowup
    {
        return None;
    }
    let mut betas = Vec::with_capacity(n_folds);
    for root in &p.roots {
        t.absorb_digest(root);
        betas.push(t.challenge_fp4());
    }
    let last = p.final_layer[0];
    for v in &p.final_layer {
        if *v != last {
            return None;
        }
        t.absorb_fp4(*v);
    }
    if !t.verify_pow(p.pow_nonce) {
        return None;
    }
    Some(Begun { betas, log_n })
}

/// Verify every query at its position; on success, the layer-0 values there.
/// Exactly `N_QUERIES` positions and queries, each path exactly as deep as
/// the tree of its layer: fewer queries are refused even if all of them check.
pub fn check(b: &Begun, p: &NoxFriProof, shift: Fp, positions: &[usize]) -> Option<Vec<Fp4>> {
    if positions.len() != N_QUERIES || p.queries.len() != N_QUERIES {
        return None;
    }
    let inv2 = Fp::from_u64(2).inv();
    let base_omega = root_of_unity(b.log_n);
    let mut out = Vec::with_capacity(positions.len());
    for (query, &q) in p.queries.iter().zip(positions) {
        if query.layers.len() != b.betas.len() || q >= 1usize << b.log_n {
            return None;
        }
        let (mut omega, mut coset, mut n) = (base_omega, shift, 1usize << b.log_n);
        let mut carried: Option<Fp4> = None;
        for (m, open) in query.layers.iter().enumerate() {
            let half = n / 2;
            let i = q % half;
            if open.path.len() != half.trailing_zeros() as usize {
                return None;
            }
            if !verify_path_digest(&p.roots[m], i, pair_leaf(open.a, open.b), &open.path) {
                return None;
            }
            let here = if q % n < half { open.a } else { open.b };
            match carried {
                None => out.push(here),
                Some(v) if v == here => {}
                Some(_) => return None,
            }
            let x = coset * omega.pow(i as u64);
            carried = Some(fold_pair(open.a, open.b, b.betas[m], x, inv2));
            omega = omega.square();
            coset = coset.square();
            n = half;
        }
        if carried != Some(p.final_layer[0]) {
            return None;
        }
    }
    Some(out)
}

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

//! The NOX STARK prover. The transcript order is the protocol, and `verify`
//! walks the same one: the context and profile, the trace root, the
//! composition coefficients, the composition root, `z`, the frame and the
//! composition columns at `z`, the DEEP coefficients, then FRI's roots, final
//! layer and proof-of-work, and last the positions every opening answers.

use super::types::{NoxQuery, NoxStarkProof};
use super::{compose, deep, ood, trace, Geometry, NoxAir};
use crate::field::{Fp, Fp4};
use crate::fri_nox::{self, NoxFriProof};
use crate::nox_params::{LOG_BLOWUP, N_QUERIES};
use crate::nox_transcript::NoxTranscript;
use crate::poly::intt;
use alloc::vec::Vec;

/// Prove that the row-major `trace` satisfies `air` under `context`; `None`
/// when the AIR does not fit the profile or the trace is not its size.
pub fn prove<A: NoxAir>(air: &A, trace: &[Fp], context: &[u8]) -> Option<NoxStarkProof> {
    let geo = Geometry::of(air)?;
    if trace.len() != geo.t * geo.width {
        return None;
    }
    let mut tr = NoxTranscript::new(context, geo.log_n)?;

    let tc = trace::coeffs(trace, &geo);
    let trace_tree = trace::commit(&tc, &geo);
    tr.absorb_digest(&trace_tree.root());
    let coeffs: Vec<Fp4> = (0..compose::num_coeffs(air)).map(|_| tr.challenge_fp4()).collect();

    let periodic = crate::par::map_slice(&air.periodic_columns(), |col| intt(col, geo.g));
    let cc = compose::columns(air, &geo, &tc, &periodic, &coeffs);
    let comp_tree = trace::commit(&cc, &geo);
    tr.absorb_digest(&comp_tree.root());

    let z = ood::draw_point(&mut tr);
    let ood_frame = ood::frame(&tc, &geo, z);
    let comp_ood = ood::columns_at(&cc, z);
    for v in ood_frame.iter().chain(&comp_ood) {
        tr.absorb_fp4(*v);
    }
    let gammas: Vec<Fp4> =
        (0..geo.width * geo.window + geo.split).map(|_| tr.challenge_fp4()).collect();
    let claims = deep::claims(&geo, &gammas, &ood_frame, &comp_ood);

    let codeword = deep::codeword(&geo, &tc, &cc, z, &gammas, &claims);
    let committed = fri_nox::commit(&codeword, geo.shift, LOG_BLOWUP, &mut tr);
    drop(codeword);
    let positions: Vec<usize> = (0..N_QUERIES).map(|_| tr.challenge_index()).collect();
    let fri_queries = fri_nox::open(&committed, &positions);
    let queries = positions
        .iter()
        .map(|&p| {
            let x = geo.point(p);
            NoxQuery {
                trace: trace::row_at(&tc, x),
                trace_path: trace_tree.open(p),
                comp: trace::row_at(&cc, x),
                comp_path: comp_tree.open(p),
            }
        })
        .collect();
    Some(NoxStarkProof {
        trace_root: trace_tree.root(),
        comp_root: comp_tree.root(),
        ood_frame,
        comp_ood,
        fri: NoxFriProof {
            roots: committed.roots,
            final_layer: committed.final_layer,
            pow_nonce: committed.pow_nonce,
            queries: fri_queries,
        },
        queries,
    })
}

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

//! The NOX STARK verifier. It reads the proof only, refuses any shape other
//! than the one the AIR and the profile fix, and never panics on a hostile one.

use super::types::NoxStarkProof;
use super::{compose, deep, ood, Geometry, NoxAir};
use crate::field::Fp4;
use crate::fri_nox;
use crate::merkle::verify_path_wide;
use crate::nox_params::{LOG_BLOWUP, N_QUERIES};
use crate::nox_transcript::NoxTranscript;
use alloc::vec::Vec;

/// Whether `proof` shows a trace satisfying `air` under `context`.
#[must_use = "a verification result must gate what it attests"]
pub fn verify<A: NoxAir>(air: &A, proof: &NoxStarkProof, context: &[u8]) -> bool {
    check(air, proof, context).is_some()
}

fn check<A: NoxAir>(air: &A, p: &NoxStarkProof, context: &[u8]) -> Option<()> {
    let geo = Geometry::of(air)?;
    let depth = geo.log_n as usize;
    if p.ood_frame.len() != geo.width * geo.window
        || p.comp_ood.len() != geo.split
        || p.queries.len() != N_QUERIES
    {
        return None;
    }
    let mut tr = NoxTranscript::new(context, geo.log_n)?;
    tr.absorb_digest(&p.trace_root);
    let coeffs: Vec<Fp4> = (0..compose::num_coeffs(air)).map(|_| tr.challenge_fp4()).collect();
    tr.absorb_digest(&p.comp_root);
    let z = ood::draw_point(&mut tr);
    for v in p.ood_frame.iter().chain(&p.comp_ood) {
        tr.absorb_fp4(*v);
    }

    // The constraints hold at z, from the claimed frame, by this side's algebra.
    let periodic = ood::periodic_at(&geo, &air.periodic_columns(), z);
    let comp_z = compose::at_z(air, &geo, z, &p.ood_frame, &periodic, &coeffs);
    if comp_z != ood::recombine(&geo, z, &p.comp_ood) {
        return None;
    }
    let gammas: Vec<Fp4> =
        (0..geo.width * geo.window + geo.split).map(|_| tr.challenge_fp4()).collect();
    let claims = deep::claims(&geo, &gammas, &p.ood_frame, &p.comp_ood);

    // The DEEP quotient is low degree, at positions drawn after its commitment.
    let begun = fri_nox::begin(&p.fri, geo.log_n, LOG_BLOWUP, &mut tr)?;
    let positions: Vec<usize> = (0..N_QUERIES).map(|_| tr.challenge_index()).collect();
    let layer0 = fri_nox::check(&begun, &p.fri, geo.shift, &positions)?;

    // And it is the quotient of the committed rows at each of them.
    for ((q, &pos), d) in p.queries.iter().zip(&positions).zip(&layer0) {
        if q.trace.len() != geo.width
            || q.comp.len() != 4 * geo.split
            || q.trace_path.len() != depth
            || q.comp_path.len() != depth
            || !verify_path_wide(&p.trace_root, pos, &q.trace, &q.trace_path)
            || !verify_path_wide(&p.comp_root, pos, &q.comp, &q.comp_path)
        {
            return None;
        }
        let x = Fp4::from_base(geo.point(pos));
        let invs: Vec<Fp4> =
            (0..geo.window).map(|k| (x - z * Fp4::from_base(geo.g.pow(k as u64))).inv()).collect();
        if deep::value(&geo, &q.trace, &q.comp, &invs, &gammas, &claims) != *d {
            return None;
        }
    }
    Some(())
}

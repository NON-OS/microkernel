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

//! A prover that is honest at every step but one, so each case leaves one of
//! the verifier's checks between the cheat and acceptance. FRI over a
//! low-degree codeword that is not the DEEP quotient meets the comparison at
//! each position; composition columns other than the ones claimed at `z`
//! leave a DEEP quotient FRI refuses; a trace breaking a constraint, proved
//! honestly, meets the composition check at `z`.

use super::types::{NoxQuery, NoxStarkProof};
use super::*;
use crate::air::{MeasuredSet, MultiMembership, Opening, Poseidon, RATE};
use crate::attest_params::LOG_ROUNDS;
use crate::fri_nox::{self, NoxFriProof};
use crate::nox_params::{LOG_BLOWUP, N_QUERIES};
use crate::nox_transcript::NoxTranscript;
use crate::poly::{intt, lde_from_coeffs};

#[derive(Clone, Copy, PartialEq)]
enum Cheat {
    Codeword,
    Composition,
}

fn air() -> MultiMembership {
    let h = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let imgs: Vec<Vec<u8>> = (0..4u8).map(|k| alloc::vec![k + 1; 64]).collect();
    let refs: Vec<&[u8]> = imgs.iter().map(|v| v.as_slice()).collect();
    let set = MeasuredSet::commit(&h, &refs);
    let open = |i: usize| Opening {
        leaf: set.leaf(i).unwrap(),
        root: set.root(),
        siblings: set.path(i).unwrap(),
        directions: (0..2).map(|k| (i >> k) & 1 == 1).collect(),
    };
    MultiMembership::new_shared_root(h, LOG_ROUNDS, set.root(), (0..3).map(open).collect())
}

/// `prove`, but for `cheat`.
fn prove_cheating<A: NoxAir>(air: &A, trace: &[Fp], cheat: Cheat) -> NoxStarkProof {
    let geo = Geometry::of(air).unwrap();
    let mut tr = NoxTranscript::new(b"ctx", geo.log_n).unwrap();
    let tc = trace::coeffs(trace, &geo);
    let trace_tree = trace::commit(&tc, &geo);
    tr.absorb_digest(&trace_tree.root());
    let coeffs: Vec<Fp4> = (0..compose::num_coeffs(air)).map(|_| tr.challenge_fp4()).collect();
    let periodic: Vec<Vec<Fp>> = air.periodic_columns().iter().map(|c| intt(c, geo.g)).collect();
    let cc = match cheat {
        Cheat::Composition => alloc::vec![alloc::vec![Fp::ZERO; geo.t]; 4 * geo.split],
        Cheat::Codeword => compose::columns(air, &geo, &tc, &periodic, &coeffs),
    };
    let comp_tree = trace::commit(&cc, &geo);
    tr.absorb_digest(&comp_tree.root());
    let z = ood::draw_point(&mut tr);
    let ood_frame = ood::frame(&tc, &geo, z);
    let mut comp_ood = ood::columns_at(&cc, z);
    if cheat == Cheat::Composition {
        let per = ood::periodic_at(&geo, &air.periodic_columns(), z);
        comp_ood[0] = compose::at_z(air, &geo, z, &ood_frame, &per, &coeffs);
    }
    ood_frame.iter().chain(&comp_ood).for_each(|v| tr.absorb_fp4(*v));
    let gammas: Vec<Fp4> =
        (0..geo.width * geo.window + geo.split).map(|_| tr.challenge_fp4()).collect();
    let claims = deep::claims(&geo, &gammas, &ood_frame, &comp_ood);
    let codeword = match cheat {
        Cheat::Composition => deep::codeword(&geo, &tc, &cc, z, &gammas, &claims),
        Cheat::Codeword => {
            let coord = |k: u64| {
                let cf: Vec<Fp> = (0..geo.t as u64).map(|i| Fp::from_u64(i * 7919 + k)).collect();
                lde_from_coeffs(&cf, geo.shift, geo.omega, geo.n)
            };
            let c: Vec<Vec<Fp>> = (1..=4).map(coord).collect();
            (0..geo.n).map(|j| from_coords(&[c[0][j], c[1][j], c[2][j], c[3][j]])).collect()
        }
    };
    let committed = fri_nox::commit(&codeword, geo.shift, LOG_BLOWUP, &mut tr);
    let positions: Vec<usize> = (0..N_QUERIES).map(|_| tr.challenge_index()).collect();
    let row = |p: usize| NoxQuery {
        trace: trace::row_at(&tc, geo.point(p)),
        trace_path: trace_tree.open(p),
        comp: trace::row_at(&cc, geo.point(p)),
        comp_path: comp_tree.open(p),
    };
    let queries = positions.iter().map(|&p| row(p)).collect();
    let fri_queries = fri_nox::open(&committed, &positions);
    let (roots, final_layer, pow_nonce) =
        (committed.roots, committed.final_layer, committed.pow_nonce);
    let fri = NoxFriProof { roots, final_layer, pow_nonce, queries: fri_queries };
    let (trace_root, comp_root) = (trace_tree.root(), comp_tree.root());
    NoxStarkProof { trace_root, comp_root, ood_frame, comp_ood, fri, queries }
}

#[test]
fn a_prover_cheating_at_one_step_is_refused() {
    let a = air();
    let p = prove_cheating(&a, &a.trace(), Cheat::Codeword);
    assert!(!verify(&a, &p, b"ctx"), "FRI over a codeword that is not the quotient verified");
    let p = prove_cheating(&a, &a.trace(), Cheat::Composition);
    assert!(!verify(&a, &p, b"ctx"), "composition columns not the claimed ones verified");
}

#[test]
fn a_trace_breaking_a_constraint_is_refused_at_z() {
    let a = air();
    let mut trace = a.trace();
    trace[3 * a.trace_width() + 1] = trace[3 * a.trace_width() + 1] + Fp::ONE;
    let p = prove(&a, &trace, b"ctx").expect("the prover runs on any trace of the size");
    assert!(!verify(&a, &p, b"ctx"), "a proof of a broken trace verified");
}

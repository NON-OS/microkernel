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

//! An honest low-degree codeword verifies and yields its own values at the
//! positions; a high-degree one, a tampered opening, a wrong root, a wrong
//! position count and the transcript of another context are refused.

use super::*;
use crate::field::{Fp, Fp2, Fp4, P};
use crate::fri::root_of_unity;
use crate::nox_transcript::NoxTranscript;
use alloc::vec::Vec;

const LOG_N: u32 = 10;
const LOG_BLOWUP: u32 = 3;

fn rnd(seed: &mut u64) -> Fp {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    Fp::from_u64(*seed % P)
}

fn fp4(seed: &mut u64) -> Fp4 {
    Fp4::new(Fp2::new(rnd(seed), rnd(seed)), Fp2::new(rnd(seed), rnd(seed)))
}

/// Evaluations over `shift * <omega>` of a polynomial with `degree` random
/// coefficients.
fn codeword(degree: usize, seed: &mut u64) -> Vec<Fp4> {
    let coeffs: Vec<Fp4> = (0..degree).map(|_| fp4(seed)).collect();
    let (shift, omega) = (Fp::from_u64(7), root_of_unity(LOG_N));
    let mut x = shift;
    (0..1usize << LOG_N)
        .map(|_| {
            let mut acc = Fp4::ZERO;
            for c in coeffs.iter().rev() {
                acc = acc * Fp4::from_base(x) + *c;
            }
            x = x * omega;
            acc
        })
        .collect()
}

fn prove(cw: &[Fp4], ctx: &[u8]) -> (NoxFriProof, Vec<usize>) {
    let mut t = NoxTranscript::new(ctx, LOG_N).unwrap();
    let c = commit(cw, Fp::from_u64(7), LOG_BLOWUP, &mut t);
    let positions: Vec<usize> = (0..16).map(|_| t.challenge_index()).collect();
    let queries = open(&c, &positions);
    (
        NoxFriProof { roots: c.roots, final_layer: c.final_layer, pow_nonce: c.pow_nonce, queries },
        positions,
    )
}

fn verify(p: &NoxFriProof, ctx: &[u8]) -> Option<(Vec<usize>, Vec<Fp4>)> {
    let mut t = NoxTranscript::new(ctx, LOG_N).unwrap();
    let b = begin(p, LOG_N, LOG_BLOWUP, &mut t)?;
    let positions: Vec<usize> = (0..16).map(|_| t.challenge_index()).collect();
    let values = check(&b, p, Fp::from_u64(7), &positions)?;
    Some((positions, values))
}

#[test]
fn honest_low_degree_verifies_and_yields_its_values() {
    let mut s = 0x1234_5678;
    let cw = codeword(1 << (LOG_N - LOG_BLOWUP), &mut s);
    let (p, positions) = prove(&cw, b"ctx");
    let (drawn, values) = verify(&p, b"ctx").expect("honest proof");
    assert_eq!(drawn, positions);
    for (q, v) in positions.iter().zip(values) {
        assert_eq!(cw[*q], v);
    }
}

#[test]
fn high_degree_is_refused() {
    let mut s = 99;
    let cw: Vec<Fp4> = (0..1usize << LOG_N).map(|_| fp4(&mut s)).collect();
    let (p, _) = prove(&cw, b"ctx");
    assert!(verify(&p, b"ctx").is_none());
}

#[test]
fn tampering_and_replay_are_refused() {
    let mut s = 5;
    let cw = codeword(1 << (LOG_N - LOG_BLOWUP), &mut s);
    let (p, _) = prove(&cw, b"ctx");
    let mut bad = p.clone();
    bad.queries[0].layers[1].a = bad.queries[0].layers[1].a + Fp4::ONE;
    assert!(verify(&bad, b"ctx").is_none());
    let mut bad = p.clone();
    bad.roots[2][0] ^= 1;
    assert!(verify(&bad, b"ctx").is_none());
    let mut bad = p.clone();
    bad.queries.pop();
    assert!(verify(&bad, b"ctx").is_none());
    assert!(verify(&p, b"other context").is_none());
}

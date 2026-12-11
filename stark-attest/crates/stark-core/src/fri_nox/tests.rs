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
//! position count, a short path and the transcript of another context are
//! refused; a pair leaf and an interior node never stand for each other.

use super::*;
use crate::field::{Fp, Fp2, Fp4, P};
use crate::fri::root_of_unity;
use crate::hash::keccak256;
use crate::merkle::verify_path_digest;
use crate::nox_params::N_QUERIES;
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
    let positions: Vec<usize> = (0..N_QUERIES).map(|_| t.challenge_index()).collect();
    let queries = open(&c, &positions);
    (
        NoxFriProof { roots: c.roots, final_layer: c.final_layer, pow_nonce: c.pow_nonce, queries },
        positions,
    )
}

fn verify(p: &NoxFriProof, ctx: &[u8]) -> Option<(Vec<usize>, Vec<Fp4>)> {
    let mut t = NoxTranscript::new(ctx, LOG_N).unwrap();
    let b = begin(p, LOG_N, LOG_BLOWUP, &mut t)?;
    let positions: Vec<usize> = (0..N_QUERIES).map(|_| t.challenge_index()).collect();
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

#[test]
fn fewer_queries_or_short_paths_are_refused() {
    let mut s = 11;
    let cw = codeword(1 << (LOG_N - LOG_BLOWUP), &mut s);
    let (p, positions) = prove(&cw, b"ctx");
    let mut t = NoxTranscript::new(b"ctx", LOG_N).unwrap();
    let b = begin(&p, LOG_N, LOG_BLOWUP, &mut t).unwrap();
    let mut fewer = p.clone();
    fewer.queries.truncate(N_QUERIES - 1);
    assert!(check(&b, &fewer, Fp::from_u64(7), &positions[..N_QUERIES - 1]).is_none());
    let mut short = p.clone();
    short.queries[0].layers[0].path.pop();
    assert!(check(&b, &short, Fp::from_u64(7), &positions).is_none());
    assert!(check(&b, &p, Fp::from_u64(7), &positions).is_some());
    let mut wrong_domain = NoxTranscript::new(b"ctx", LOG_N + 1).unwrap();
    assert!(begin(&p, LOG_N, LOG_BLOWUP, &mut wrong_domain).is_none());
}

/// The interior node hash of `merkle::hash`, rebuilt here to compare domains.
fn node(l: &[u8; 32], r: &[u8; 32]) -> [u8; 32] {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"NONOS-STARK-MERKLE-NODE");
    buf.extend_from_slice(l);
    buf.extend_from_slice(r);
    keccak256(&buf)
}

#[test]
fn pair_leaves_and_interior_nodes_never_stand_for_each_other() {
    let mut s = 3;
    for _ in 0..64 {
        let (a, b) = (fp4(&mut s), fp4(&mut s));
        // The same 64 bytes hashed as a pair leaf and as a node differ.
        let mut bytes = [0u8; 64];
        for (k, c) in a.coords().iter().chain(b.coords().iter()).enumerate() {
            bytes[k * 8..k * 8 + 8].copy_from_slice(&c.value().to_le_bytes());
        }
        let (l, r): ([u8; 32], [u8; 32]) =
            (bytes[..32].try_into().unwrap(), bytes[32..].try_into().unwrap());
        assert_ne!(pair_leaf(a, b), node(&l, &r));
    }
    // A tree of four pair leaves: its interior node does not verify as a
    // leaf one level up, and a leaf does not verify as that interior node.
    let leaves: Vec<[u8; 32]> = (0..4).map(|_| pair_leaf(fp4(&mut s), fp4(&mut s))).collect();
    let (n01, n23) = (node(&leaves[0], &leaves[1]), node(&leaves[2], &leaves[3]));
    let root = node(&n01, &n23);
    assert!(verify_path_digest(&root, 0, leaves[0], &[leaves[1], n23]));
    assert!(!verify_path_digest(&root, 0, leaves[0], &[n23]));
    assert!(!verify_path_digest(&root, 0, n01, &[leaves[1], n23]));
}

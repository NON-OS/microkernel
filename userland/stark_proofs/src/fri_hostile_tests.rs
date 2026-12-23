// NONOS Operating System (AGPL-3.0-or-later)
//! A FRI prover that is honest at every step but one. Its layers are all
//! committed and every opening carries a valid path, so each case leaves one
//! fold check between the cheat and acceptance: a layer that is not the fold of
//! the one before, a final layer that is not the fold of the last, and a final
//! layer that is not one constant.

use crate::crypto::stark::field::{Fp, Fp2};
use crate::crypto::stark::fri::{fold_ext, root_of_unity};
use crate::crypto::stark::fri_ext::{fri_verify_ext, FriProofExt, LayerOpeningExt, QueryProofExt};
use crate::crypto::stark::merkle::MerkleTree;
use crate::crypto::stark::poly::lde_from_coeffs;
use crate::crypto::stark::transcript::Transcript;
use alloc::vec::Vec;

const LOG_N: u32 = 10;
const LOG_BLOWUP: u32 = 4;
const QUERIES: usize = 8;
const GRIND: u32 = 4;

#[derive(Clone, Copy, PartialEq)]
enum Cheat {
    None,
    Layer,
    FinalShifted,
    FinalNotConstant,
}

fn shift() -> Fp {
    Fp::from_u64(7)
}

/// A low-degree codeword: a polynomial of degree below `n / blowup`.
fn codeword() -> Vec<Fp2> {
    let n = 1usize << LOG_N;
    let coeffs = |k: u64| (0..(n >> LOG_BLOWUP) as u64).map(|i| Fp::from_u64(i * 31 + k)).collect();
    let c0: Vec<Fp> = coeffs(1);
    let c1: Vec<Fp> = coeffs(2);
    let (e0, e1) = (
        lde_from_coeffs(&c0, shift(), root_of_unity(LOG_N), n),
        lde_from_coeffs(&c1, shift(), root_of_unity(LOG_N), n),
    );
    e0.into_iter().zip(e1).map(|(a, b)| Fp2::new(a, b)).collect()
}

fn prove(cheat: Cheat) -> FriProofExt {
    let cw = codeword();
    let n = cw.len();
    let n_folds = (LOG_N - LOG_BLOWUP) as usize;
    let inv2 = Fp::from_u64(2).inv();
    let mut t = Transcript::new(b"NONOS-STARK-FRI-EXT");
    let (mut current, mut layers, mut trees, mut roots) = (cw, Vec::new(), Vec::new(), Vec::new());
    let (mut omega, mut coset) = (root_of_unity(LOG_N), shift());
    for m in 0..n_folds {
        let tree = MerkleTree::commit_ext(&current);
        t.absorb_digest(&tree.root());
        let beta = t.challenge_fp2();
        let mut next = fold_ext(&current, beta, coset, omega, inv2);
        if cheat == Cheat::Layer && m == 0 {
            next.iter_mut().for_each(|v| *v = *v + Fp2::ONE);
        }
        roots.push(tree.root());
        layers.push(core::mem::replace(&mut current, next));
        trees.push(tree);
        omega = omega.square();
        coset = coset.square();
    }
    match cheat {
        Cheat::FinalShifted => current.iter_mut().for_each(|v| *v = *v + Fp2::ONE),
        Cheat::FinalNotConstant => current[1] = current[1] + Fp2::ONE,
        _ => {}
    }
    for v in &current {
        t.absorb_fp(v.c0);
        t.absorb_fp(v.c1);
    }
    let pow_nonce = t.grind(GRIND);
    let queries = (0..QUERIES)
        .map(|_| {
            let q = t.challenge_index(n);
            let layers = (0..n_folds)
                .map(|m| {
                    let (half, i) = (n >> (m + 1), q % (n >> (m + 1)));
                    LayerOpeningExt {
                        a: layers[m][i],
                        a_path: trees[m].open(i),
                        b: layers[m][i + half],
                        b_path: trees[m].open(i + half),
                    }
                })
                .collect();
            QueryProofExt { layers }
        })
        .collect();
    FriProofExt { roots, final_layer: current, queries, pow_nonce }
}

fn holds(p: &FriProofExt) -> bool {
    fri_verify_ext(p, shift(), LOG_N, LOG_BLOWUP, QUERIES, GRIND)
}

#[test]
fn the_honest_prover_here_verifies() {
    assert!(holds(&prove(Cheat::None)), "the reference prover of these cases is refused");
}

#[test]
fn a_layer_that_is_not_the_fold_of_the_last_is_refused() {
    assert!(!holds(&prove(Cheat::Layer)), "an inconsistent layer verified");
}

#[test]
fn a_final_layer_that_is_not_the_last_fold_is_refused() {
    assert!(!holds(&prove(Cheat::FinalShifted)), "a shifted final layer verified");
}

#[test]
fn a_final_layer_that_is_not_constant_is_refused() {
    assert!(!holds(&prove(Cheat::FinalNotConstant)), "a non-constant final layer verified");
}

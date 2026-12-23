// NONOS Operating System (AGPL-3.0-or-later)
//! The NOX FRI against a prover honest at every step but one, every pair on a
//! valid path, so one fold check stands between each cheat and acceptance: a
//! layer that is not the last fold, a final layer that is not, or not constant.

use crate::crypto::stark::field::{Fp, Fp2, Fp4};
use crate::crypto::stark::fri::root_of_unity;
use crate::crypto::stark::fri_nox::{
    begin, check, fold_layer, pair_leaf, NoxFriProof, NoxFriQuery, PairOpening,
};
use crate::crypto::stark::merkle::MerkleTree;
use crate::crypto::stark::nox_params::{LOG_BLOWUP, N_QUERIES};
use crate::crypto::stark::nox_transcript::NoxTranscript;
use crate::crypto::stark::poly::lde_from_coeffs;
use alloc::vec::Vec;

const LOG_N: u32 = 12;

#[derive(Clone, Copy, PartialEq)]
enum Cheat {
    None,
    Layer,
    FinalShifted,
    FinalNotConstant,
}

/// A codeword of degree below `n / blowup` over `7 * <omega>`.
fn codeword() -> Vec<Fp4> {
    let n = 1usize << LOG_N;
    let coord = |k: u64| {
        let cf: Vec<Fp> =
            (0..(n >> LOG_BLOWUP) as u64).map(|i| Fp::from_u64(i * 131 + k)).collect();
        lde_from_coeffs(&cf, Fp::from_u64(7), root_of_unity(LOG_N), n)
    };
    let c: Vec<Vec<Fp>> = (1..=4).map(coord).collect();
    (0..n).map(|j| Fp4::new(Fp2::new(c[0][j], c[1][j]), Fp2::new(c[2][j], c[3][j]))).collect()
}

fn prove(cheat: Cheat) -> NoxFriProof {
    let mut t = NoxTranscript::new(b"c", LOG_N).unwrap();
    let inv2 = Fp::from_u64(2).inv();
    let (mut omega, mut coset) = (root_of_unity(LOG_N), Fp::from_u64(7));
    let (mut current, mut layers, mut trees, mut roots) =
        (codeword(), Vec::new(), Vec::new(), Vec::new());
    for m in 0..(LOG_N - LOG_BLOWUP) {
        let half = current.len() / 2;
        let leaves = (0..half).map(|i| pair_leaf(current[i], current[i + half])).collect();
        let tree = MerkleTree::from_leaf_digests(leaves, [0u8; 32]);
        t.absorb_digest(&tree.root());
        let mut next = fold_layer(&current, t.challenge_fp4(), coset, omega, inv2);
        if cheat == Cheat::Layer && m == 0 {
            next.iter_mut().for_each(|v| *v = *v + Fp4::ONE);
        }
        roots.push(tree.root());
        layers.push(core::mem::replace(&mut current, next));
        trees.push(tree);
        (omega, coset) = (omega.square(), coset.square());
    }
    match cheat {
        Cheat::FinalShifted => current.iter_mut().for_each(|v| *v = *v + Fp4::ONE),
        Cheat::FinalNotConstant => current[1] = current[1] + Fp4::ONE,
        _ => {}
    }
    current.iter().for_each(|v| t.absorb_fp4(*v));
    let pow_nonce = t.grind();
    let queries = (0..N_QUERIES)
        .map(|_| t.challenge_index())
        .map(|q| NoxFriQuery {
            layers: layers
                .iter()
                .zip(&trees)
                .map(|(l, tree)| {
                    let (half, i) = (l.len() / 2, q % (l.len() / 2));
                    PairOpening { a: l[i], b: l[i + half], path: tree.open(i) }
                })
                .collect(),
        })
        .collect();
    NoxFriProof { roots, final_layer: current, pow_nonce, queries }
}

fn holds(p: &NoxFriProof) -> bool {
    let mut t = NoxTranscript::new(b"c", LOG_N).unwrap();
    begin(p, LOG_N, LOG_BLOWUP, &mut t).is_some_and(|b| {
        let positions: Vec<usize> = (0..N_QUERIES).map(|_| t.challenge_index()).collect();
        check(&b, p, Fp::from_u64(7), &positions).is_some()
    })
}

#[test]
fn each_fold_inconsistency_is_refused() {
    assert!(holds(&prove(Cheat::None)), "the reference prover of these cases is refused");
    assert!(!holds(&prove(Cheat::Layer)), "a layer that is not the last fold verified");
    assert!(!holds(&prove(Cheat::FinalShifted)), "a shifted final layer verified");
    assert!(!holds(&prove(Cheat::FinalNotConstant)), "a non-constant final layer verified");
}

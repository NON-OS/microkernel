// NONOS Operating System (AGPL-3.0-or-later)
//! An aggregate whose proof has the wrong shape, or a word outside the field,
//! is refused, never trusted or panicked on. Each shape case parses the proof
//! of a real aggregate, changes one count or one length the verifier checks,
//! and writes it back well formed, so only the verifier's own checks stand
//! between it and the table.

use crate::crypto::stark::air::{build_aggregate, verify_aggregate, MeasuredSet, Poseidon, RATE};
use crate::crypto::stark::attest_params::LOG_ROUNDS;
use crate::crypto::stark::field::{Fp, P};
use crate::crypto::stark::nox_stark::{decode, encode, NoxStarkProof};
use alloc::vec::Vec;

const PROOF_AT: usize = 19 + 2 * 40 + 2 * 32;

fn enrolled() -> (Poseidon, [Fp; RATE], Vec<u8>) {
    let h = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let imgs: Vec<Vec<u8>> = (0..2u8).map(|k| alloc::vec![k + 1; 64]).collect();
    let refs: Vec<&[u8]> = imgs.iter().map(|v| v.as_slice()).collect();
    let set = MeasuredSet::commit(&h, &refs);
    let blob = build_aggregate(&h, LOG_ROUNDS, &set, &[0x11, 0x22], 3).expect("the set enrolls");
    (h, set.root(), blob)
}

/// Whether the aggregate still verifies after `edit` reshapes its proof.
fn holds_after(edit: impl Fn(&mut NoxStarkProof)) -> bool {
    let (h, root, blob) = enrolled();
    let mut proof = decode(&blob[PROOF_AT..]).expect("the proof parses");
    edit(&mut proof);
    let mut out = blob[..PROOF_AT].to_vec();
    out.extend_from_slice(&encode(&proof));
    verify_aggregate(&h, LOG_ROUNDS, root, &out).is_some()
}

type Edit = fn(&mut NoxStarkProof);

/// Each case must be refused; `what` names it in the failure.
fn refused(cases: &[(&str, Edit)]) {
    for (what, edit) in cases {
        assert!(!holds_after(edit), "{what} verified");
    }
}

#[test]
fn the_rewritten_proof_verifies_unchanged() {
    assert!(holds_after(|_| {}), "a proof written back unchanged no longer verifies");
}

#[test]
fn a_query_more_or_less_is_refused() {
    refused(&[
        ("a query fewer", |p| assert!(p.queries.pop().is_some())),
        ("a query more", |p| p.queries.push(p.queries[0].clone())),
    ]);
}

#[test]
fn a_frame_or_a_row_of_another_width_is_refused() {
    refused(&[
        ("a short frame", |p| assert!(p.ood_frame.pop().is_some())),
        ("a long frame", |p| p.ood_frame.push(p.ood_frame[0])),
        ("a composition column fewer", |p| assert!(p.comp_ood.pop().is_some())),
        ("a composition column more", |p| p.comp_ood.push(p.comp_ood[0])),
        ("a short trace row", |p| assert!(p.queries[0].trace.pop().is_some())),
        ("a long trace row", |p| p.queries[0].trace.push(Fp::ZERO)),
        ("a short composition row", |p| assert!(p.queries[0].comp.pop().is_some())),
        ("a long composition row", |p| p.queries[0].comp.push(Fp::ZERO)),
    ]);
}

#[test]
fn a_path_of_another_depth_is_refused() {
    refused(&[
        ("a short trace path", |p| assert!(p.queries[0].trace_path.pop().is_some())),
        ("a short composition path", |p| assert!(p.queries[0].comp_path.pop().is_some())),
        ("a short pair path", |p| assert!(p.fri.queries[0].layers[0].path.pop().is_some())),
    ]);
}

#[test]
fn a_fri_proof_of_another_shape_is_refused() {
    refused(&[
        ("a fold fewer", |p| assert!(p.fri.roots.pop().is_some())),
        ("a fold more", |p| p.fri.roots.push(p.fri.roots[0])),
        ("a short final layer", |p| assert!(p.fri.final_layer.pop().is_some())),
        ("an empty final layer", |p| p.fri.final_layer.clear()),
        ("a FRI query fewer", |p| assert!(p.fri.queries.pop().is_some())),
        ("a layer fewer", |p| assert!(p.fri.queries[0].layers.pop().is_some())),
    ]);
}

#[test]
fn a_word_past_the_modulus_is_refused() {
    let (h, root, mut blob) = enrolled();
    // The first word of the frame, after the two roots and its count.
    let at = PROOF_AT + 68;
    blob[at..at + 8].copy_from_slice(&P.to_le_bytes());
    assert!(decode(&blob[PROOF_AT..]).is_none(), "a word equal to the modulus parsed");
    assert!(verify_aggregate(&h, LOG_ROUNDS, root, &blob).is_none(), "the aggregate verified");
}

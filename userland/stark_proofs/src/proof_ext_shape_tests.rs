// NONOS Operating System (AGPL-3.0-or-later)
//! A format 7 proof of the wrong shape, or with a word outside the field, is
//! refused, never trusted or panicked on. Each shape case parses a real proof,
//! changes one count or one length the verifier checks, and writes it back well
//! formed, so only the verifier's own shape checks stand between it and a pass.

use crate::crypto::stark::air::{
    deserialize_proof_ext, serialize_proof_ext, stark_prove_ext_blown_bound,
    stark_verify_ext_blown_bound, MeasuredSet, MultiMembership, Opening, Poseidon, StarkProofExt,
    StarkQueryExt, RATE,
};
use crate::crypto::stark::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};
use crate::crypto::stark::field::{Fp, P};
use alloc::vec::Vec;

fn air() -> MultiMembership {
    let h = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let imgs: Vec<Vec<u8>> = (0..2u8).map(|k| alloc::vec![k + 1; 64]).collect();
    let refs: Vec<&[u8]> = imgs.iter().map(|v| v.as_slice()).collect();
    let set = MeasuredSet::commit(&h, &refs);
    let openings = (0..2usize)
        .map(|i| Opening {
            leaf: set.leaf(i).unwrap(),
            root: set.root(),
            siblings: set.path(i).unwrap(),
            directions: alloc::vec![i == 1],
        })
        .collect();
    MultiMembership::new_shared_root(h, LOG_ROUNDS, set.root(), openings)
}

fn proved() -> (MultiMembership, Vec<u8>) {
    let a = air();
    let p =
        stark_prove_ext_blown_bound(&a, &a.trace(), N_QUERIES, GRIND_BITS, EXTRA_BLOWUP_BITS, b"c");
    (a, serialize_proof_ext(&p))
}

/// Whether the proof still verifies after `edit` reshapes it.
fn holds_after(edit: impl Fn(&mut StarkProofExt)) -> bool {
    let (a, bytes) = proved();
    let mut p = deserialize_proof_ext(&bytes).expect("the proof parses");
    edit(&mut p);
    let p = deserialize_proof_ext(&serialize_proof_ext(&p)).expect("a reshaped proof still parses");
    stark_verify_ext_blown_bound(&a, &p, N_QUERIES, GRIND_BITS, EXTRA_BLOWUP_BITS, b"c")
}

fn copy(q: &StarkQueryExt) -> StarkQueryExt {
    StarkQueryExt {
        deep: q.deep,
        deep_path: q.deep_path.clone(),
        trace: q.trace.clone(),
        trace_path: q.trace_path.clone(),
        comp: q.comp,
        comp_path: q.comp_path.clone(),
    }
}

#[test]
fn the_rewritten_proof_verifies_unchanged() {
    assert!(holds_after(|_| {}), "a proof written back unchanged no longer verifies");
}

#[test]
fn a_query_more_or_less_is_refused() {
    assert!(!holds_after(|p| assert!(p.queries.pop().is_some())), "a query fewer verified");
    assert!(!holds_after(|p| p.queries.push(copy(&p.queries[0]))), "a query more verified");
}

#[test]
fn a_frame_or_a_trace_row_of_another_width_is_refused() {
    assert!(!holds_after(|p| assert!(p.ood_frame.pop().is_some())), "a short frame verified");
    assert!(!holds_after(|p| p.ood_frame.push(p.ood_frame[0])), "a long frame verified");
    assert!(
        !holds_after(|p| assert!(p.queries[0].trace.pop().is_some())),
        "a short trace row verified"
    );
    assert!(!holds_after(|p| p.queries[0].trace.push(Fp::ZERO)), "a long trace row verified");
}

#[test]
fn a_fri_proof_of_another_shape_is_refused() {
    assert!(!holds_after(|p| assert!(p.fri.roots.pop().is_some())), "a fold fewer verified");
    assert!(!holds_after(|p| p.fri.roots.push(p.fri.roots[0])), "a fold more verified");
    assert!(
        !holds_after(|p| assert!(p.fri.final_layer.pop().is_some())),
        "a short final layer verified"
    );
    assert!(!holds_after(|p| p.fri.final_layer.clear()), "an empty final layer verified");
    assert!(!holds_after(|p| assert!(p.fri.queries.pop().is_some())), "a FRI query fewer verified");
    assert!(
        !holds_after(|p| assert!(p.fri.queries[0].layers.pop().is_some())),
        "a layer fewer verified"
    );
}

#[test]
fn a_word_past_the_modulus_is_refused() {
    let (_, mut bytes) = proved();
    // The first word of the frame, after the two roots and its count.
    bytes[68..76].copy_from_slice(&P.to_le_bytes());
    assert!(deserialize_proof_ext(&bytes).is_none(), "a word equal to the modulus parsed");
}

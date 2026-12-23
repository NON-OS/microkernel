// NONOS Operating System (AGPL-3.0-or-later)
//! The NOX STARK engine on the membership AIR of the boot aggregate.

use crate::crypto::stark::air::{MeasuredSet, MultiMembership, Opening, Poseidon, RATE};
use crate::crypto::stark::attest_params::LOG_ROUNDS;
use crate::crypto::stark::field::Fp;
use crate::crypto::stark::nox_stark::{decode, encode, prove, verify, NoxStarkProof};
use alloc::vec::Vec;

fn air(slots: usize, enrolled: usize) -> MultiMembership {
    let h = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let imgs: Vec<Vec<u8>> = (0..slots).map(|k| alloc::vec![k as u8 + 1; 64]).collect();
    let refs: Vec<&[u8]> = imgs.iter().map(|v| v.as_slice()).collect();
    let set = MeasuredSet::commit(&h, &refs);
    let openings = (0..enrolled)
        .map(|i| {
            let siblings = set.path(i).unwrap();
            let depth = siblings.len();
            Opening {
                leaf: set.leaf(i).unwrap(),
                root: set.root(),
                siblings,
                directions: (0..depth).map(|k| (i >> k) & 1 == 1).collect(),
            }
        })
        .collect();
    MultiMembership::new_shared_root(h, LOG_ROUNDS, set.root(), openings)
}

fn proved() -> (MultiMembership, NoxStarkProof) {
    let a = air(4, 3);
    let p = prove(&a, &a.trace(), b"ctx").expect("the AIR fits the profile");
    (a, p)
}

#[test]
fn a_proof_verifies_and_round_trips() {
    let (a, p) = proved();
    assert!(verify(&a, &p, b"ctx"), "an honest proof was refused");
    let bytes = encode(&p);
    assert_eq!(decode(&bytes).as_ref(), Some(&p), "the proof does not round-trip");
    let mut longer = bytes.clone();
    longer.push(0);
    assert!(decode(&longer).is_none(), "a proof with a byte after it parsed");
    assert!(decode(&bytes[..bytes.len() - 1]).is_none(), "a cut proof parsed");
}

#[test]
fn another_context_is_refused() {
    let (a, p) = proved();
    assert!(!verify(&a, &p, b"cty"), "the proof verified under another context");
}

#[test]
fn a_changed_trace_is_refused() {
    let a = air(4, 3);
    let mut trace = a.trace();
    trace[5] = trace[5] + Fp::ONE;
    if let Some(p) = prove(&a, &trace, b"ctx") {
        assert!(!verify(&a, &p, b"ctx"), "a proof of a broken trace verified");
    }
}

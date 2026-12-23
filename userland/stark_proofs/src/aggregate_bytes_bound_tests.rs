// NONOS Operating System (AGPL-3.0-or-later)
//! Every byte of an aggregate is bound. A blob the kernel accepts must be the
//! one the prover wrote: one changed bit anywhere, one byte more or less, or
//! the right bytes checked under other parameters, attest nothing. The header,
//! the entries and the paths are flipped at every byte; the proof at a stride
//! here, and at every byte in the ignored run below.

use crate::crypto::stark::air::{build_aggregate, verify_aggregate, MeasuredSet, Poseidon, RATE};
use crate::crypto::stark::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};
use crate::crypto::stark::field::Fp;
use alloc::vec::Vec;

const SLOTS: usize = 4;
const ENROLLED: usize = 3;
const DEPTH: usize = 2;
const PROOF_AT: usize = 19 + ENROLLED * 40 + ENROLLED * DEPTH * 32;

fn enrolled() -> (Poseidon, [Fp; RATE], Vec<u8>) {
    let h = Poseidon::new(LOG_ROUNDS, [Fp::ZERO; RATE]);
    let imgs: Vec<Vec<u8>> =
        (0..SLOTS).map(|k| (0..256usize).map(|i| (i * 13 + k * 5 + 3) as u8).collect()).collect();
    let refs: Vec<&[u8]> = imgs.iter().map(|v| v.as_slice()).collect();
    let set = MeasuredSet::commit(&h, &refs);
    let caps: Vec<u64> = (0..ENROLLED as u64).map(|i| 0x11 | (i << 40)).collect();
    let blob =
        build_aggregate(&h, LOG_ROUNDS, &set, &caps, 7, N_QUERIES, GRIND_BITS, EXTRA_BLOWUP_BITS)
            .expect("the set should enroll");
    (h, set.root(), blob)
}

fn holds(h: &Poseidon, root: [Fp; RATE], blob: &[u8]) -> bool {
    verify_aggregate(h, LOG_ROUNDS, root, blob, N_QUERIES, GRIND_BITS, EXTRA_BLOWUP_BITS).is_some()
}

/// Positions of `blob` where flipping the low or the high bit still verifies.
fn malleable(
    h: &Poseidon,
    root: [Fp; RATE],
    blob: &[u8],
    at: impl Iterator<Item = usize>,
) -> Vec<usize> {
    let mut b = blob.to_vec();
    let mut out = Vec::new();
    for i in at {
        for bit in [0x01u8, 0x80] {
            b[i] ^= bit;
            if holds(h, root, &b) {
                out.push(i);
            }
            b[i] ^= bit;
        }
    }
    out
}

#[test]
fn the_unchanged_blob_verifies() {
    let (h, root, blob) = enrolled();
    assert!(holds(&h, root, &blob), "the blob this test flips does not verify as built");
}

#[test]
fn every_header_entry_and_path_byte_is_bound() {
    let (h, root, blob) = enrolled();
    let bad = malleable(&h, root, &blob, 0..PROOF_AT);
    assert!(bad.is_empty(), "bytes {bad:?} of the header, entries or paths are not bound");
}

#[test]
fn the_proof_is_bound_at_a_stride() {
    let (h, root, blob) = enrolled();
    let at = (PROOF_AT..blob.len()).step_by(509).chain(blob.len() - 64..blob.len());
    let bad = malleable(&h, root, &blob, at);
    assert!(bad.is_empty(), "proof bytes {bad:?} are not bound");
}

#[test]
#[ignore = "every byte of the proof: run with --release -- --ignored"]
fn every_proof_byte_is_bound() {
    let (h, root, blob) = enrolled();
    let bad = malleable(&h, root, &blob, PROOF_AT..blob.len());
    assert!(bad.is_empty(), "proof bytes {bad:?} are not bound");
}

#[test]
fn a_longer_blob_is_refused() {
    let (h, root, mut blob) = enrolled();
    for tail in [0u8, 0xff] {
        blob.push(tail);
        assert!(!holds(&h, root, &blob), "a blob with {tail:#x} appended verified");
        blob.pop();
    }
}

#[test]
fn a_blob_verifies_only_under_its_own_parameters() {
    let (h, root, blob) = enrolled();
    let q = N_QUERIES;
    let (g, e) = (GRIND_BITS, EXTRA_BLOWUP_BITS);
    for (r, q, g, e) in [
        (LOG_ROUNDS + 1, q, g, e),
        (LOG_ROUNDS, q - 1, g, e),
        (LOG_ROUNDS, q + 1, g, e),
        (LOG_ROUNDS, q, g, e + 1),
        (LOG_ROUNDS, q, g, e - 1),
    ] {
        let h2 = Poseidon::new(r, [Fp::ZERO; RATE]);
        let hh = if r == LOG_ROUNDS { &h } else { &h2 };
        let ok = verify_aggregate(hh, r, root, &blob, q, g, e).is_some();
        assert!(!ok, "the blob verified under rounds {r}, queries {q}, grind {g}, blowup {e}");
    }
}

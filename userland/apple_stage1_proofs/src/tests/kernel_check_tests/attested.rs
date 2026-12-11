// NONOS Operating System (AGPL-3.0-or-later)
//! Admission, the only way to the `Admitted` the stage places and hands
//! over as checked: the signatures first, then the self-attestation over
//! exactly the signed kernel and its proof. An image refused at either step
//! yields no `Admitted`, so it never reaches `handoff_write::write` or its
//! `kernel_sig_ok`; one with no proof is refused without asking the verifier.

use super::*;
use crate::admitted::{admit, Admitted, NotAdmitted};
use std::cell::Cell;

/// The path of the stage, signatures then attestation, with `holds` standing for
/// the verifier answer and the calls it got counted.
fn admission<'a>(
    img: &'a [u8],
    k: &Keys,
    holds: bool,
    calls: &Cell<u32>,
) -> Result<Admitted<'a>, Result<Refused, NotAdmitted>> {
    admission_at(img, k, holds, calls, 0)
}

fn admission_at<'a>(
    img: &'a [u8],
    k: &Keys,
    holds: bool,
    calls: &Cell<u32>,
    floor: u32,
) -> Result<Admitted<'a>, Result<Refused, NotAdmitted>> {
    let s = signed(img, &anchors(k)).map_err(Ok)?;
    let (kernel, proof) = (s.kernel, s.proof);
    admit(s, floor, |seen_kernel, seen_proof| {
        calls.set(calls.get() + 1);
        assert_eq!(seen_kernel, kernel, "the verifier sees the signed kernel");
        assert_eq!(Some(seen_proof), proof, "and the footer's proof");
        holds
    })
    .map_err(Err)
}

#[test]
fn both_checks_holding_admit_the_signed_kernel_and_its_hash() {
    let k = keys(21);
    let (img, _) = image(&k, &kernel(), Some(&proof()), ROLLBACK);
    let calls = Cell::new(0);
    let a = admission(&img, &k, true, &calls).unwrap();
    assert_eq!(a.kernel(), &kernel()[..]);
    assert_eq!(a.hash(), blake3::hash(&kernel()).as_bytes());
    assert_eq!(calls.get(), 1);
}

#[test]
fn a_proof_that_does_not_hold_admits_nothing() {
    let k = keys(22);
    let (img, _) = image(&k, &kernel(), Some(&proof()), ROLLBACK);
    let calls = Cell::new(0);
    assert_eq!(admission(&img, &k, false, &calls).unwrap_err(), Err(NotAdmitted::Attestation));
    assert_eq!(calls.get(), 1);
}

#[test]
fn no_proof_admits_nothing_and_asks_no_verifier() {
    let k = keys(23);
    let (img, _) = image(&k, &kernel(), None, ROLLBACK);
    let calls = Cell::new(0);
    assert_eq!(admission(&img, &k, true, &calls).unwrap_err(), Err(NotAdmitted::NoProof));
    assert_eq!(calls.get(), 0);
}

#[test]
fn an_image_refused_at_its_signatures_never_reaches_the_attestation() {
    let k = keys(24);
    let (img, l) = image(&k, &kernel(), Some(&proof()), ROLLBACK);
    let calls = Cell::new(0);
    for at in [l.kernel.0 + 4, l.sig.0 + 40, l.sig.0 + 136, img.len() - 64 + 56] {
        let mut m = img.clone();
        m[at] ^= 0x01;
        let r = admission(&m, &k, true, &calls);
        assert!(matches!(r, Err(Ok(_))), "byte {at}: {r:?}");
    }
    let other = keys(25);
    assert!(matches!(admission(&img, &other, true, &calls), Err(Ok(Refused::Signer))));
    assert_eq!(calls.get(), 0, "a refused image is never attested, so never admitted");
}

#[test]
fn a_kernel_below_the_stage_floor_is_refused_before_its_proof_runs() {
    let k = keys(26);
    let (img, _) = image(&k, &kernel(), Some(&proof()), ROLLBACK);
    let calls = Cell::new(0);
    let r = admission_at(&img, &k, true, &calls, ROLLBACK + 1);
    assert_eq!(
        r.unwrap_err(),
        Err(NotAdmitted::BelowFloor { index: ROLLBACK, floor: ROLLBACK + 1 })
    );
    assert_eq!(calls.get(), 0, "the proof is never run for an older kernel");
    assert!(admission_at(&img, &k, true, &calls, ROLLBACK).is_ok(), "at the floor it boots");
    assert!(admission_at(&img, &k, true, &calls, 0).is_ok());
}

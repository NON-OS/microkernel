// NONOS Operating System (AGPL-3.0-or-later)
//! Refusal of keys the stage was not built to trust, of a bundle forging the
//! trusted ids, and of footers and images the loader would not read.

use super::*;

#[test]
fn keys_it_was_not_built_to_trust_are_refused() {
    let (signer, trusted) = (keys(6), keys(7));
    let (img, _) = image(&signer, &kernel(), None, ROLLBACK);
    assert_eq!(signed(&img, &anchors(&trusted)).unwrap_err(), Refused::Signer);
    // A bundle that claims the trusted ids, but whose signatures are another.
    let mut forged = img.clone();
    let sig = img.len() - 64 - 3445;
    forged[sig + 8..sig + 40].copy_from_slice(&trusted.ed_id);
    forged[sig + 104..sig + 136].copy_from_slice(&mldsa65_id(&trusted.pq_pub));
    assert_eq!(
        signed(&forged, &anchors(&trusted)).unwrap_err(),
        Refused::Signature { ed25519: false, mldsa65: false }
    );
}

#[test]
fn a_footer_the_loader_would_not_read_is_refused() {
    let k = keys(8);
    let p = proof();
    let (img, l) = image(&k, &kernel(), Some(&p), ROLLBACK);
    let f = img.len() - 64;
    let image_err = |m: &[u8]| match signed(m, &anchors(&k)) {
        Err(Refused::Image(e)) => e,
        other => panic!("want an image refusal, got {other:?}"),
    };
    // Each footer field the loader reads, set to what it refuses.
    for (at, v) in [(f, b'X'), (f + 8, 2), (f + 12, 2), (f + 13, 1), (f + 16, 1), (f + 28, 0xff)] {
        let mut m = img.clone();
        m[at] = v;
        let _ = image_err(&m);
    }
    let mut m = img.clone();
    m[l.kernel.0] = 0;
    assert_eq!(image_err(&m), ImageValidationError::KernelNotElf);
    let mut m = img.clone();
    m[l.proof.0] ^= 1;
    assert_eq!(image_err(&m), ImageValidationError::ProofMagicInvalid);
    assert!(matches!(signed(&img[..f], &anchors(&k)), Err(Refused::Image(_))), "no footer");
    assert!(matches!(signed(&[], &anchors(&k)), Err(Refused::Image(_))));
}

#[test]
fn the_stage_requires_proof_for_a_native_kernel_path() {
    let k = keys(8);
    let mut path = [0; nonos_attest_path::LEN_V5];
    path[..8].copy_from_slice(&nonos_attest_path::MAGIC_V5);
    path[8] = nonos_attest_path::DEPTH_V5 as u8;
    let (img, _) = image(&k, &kernel(), Some(&path), ROLLBACK);
    assert_eq!(
        signed(&img, &anchors(&k)).unwrap_err(),
        Refused::Image(ImageValidationError::ProofRequired)
    );
}

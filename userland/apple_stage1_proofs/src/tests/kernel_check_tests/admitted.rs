// NONOS Operating System (AGPL-3.0-or-later)
//! A well signed image admitted with its hash, rollback index and proof, and
//! refused when a kernel byte, the rollback index, a signature or a signer id
//! changes.

use super::*;

#[test]
fn a_well_signed_image_is_admitted() {
    let k = keys(1);
    let p = proof();
    let (img, _) = image(&k, &kernel(), Some(&p), ROLLBACK);
    let s = signed(&img, &anchors(&k)).unwrap();
    assert_eq!(s.kernel, &kernel()[..]);
    assert_eq!(s.hash, *blake3::hash(&kernel()).as_bytes());
    assert_eq!(s.rollback_index, ROLLBACK);
    assert_eq!(s.proof, Some(&p[..]));
    let (bare, _) = image(&k, &kernel(), None, ROLLBACK);
    assert_eq!(signed(&bare, &anchors(&k)).unwrap().proof, None, "no proof, said so");
}

#[test]
fn every_kernel_byte_is_covered() {
    let k = keys(2);
    let (img, l) = image(&k, &kernel(), None, ROLLBACK);
    for at in (l.kernel.0 + 4..l.kernel.1).step_by(97) {
        let mut m = img.clone();
        m[at] ^= 0x80;
        assert_eq!(
            signed(&m, &anchors(&k)).unwrap_err(),
            Refused::Signature { ed25519: false, mldsa65: false },
            "byte {at}"
        );
    }
}

#[test]
fn the_rollback_index_is_signed() {
    let k = keys(3);
    let (mut img, _) = image(&k, &kernel(), None, ROLLBACK);
    let at = img.len() - 64 + 56;
    img[at] = 8;
    assert_eq!(
        signed(&img, &anchors(&k)).unwrap_err(),
        Refused::Signature { ed25519: false, mldsa65: false }
    );
}

#[test]
fn each_signature_is_checked_on_its_own() {
    let k = keys(4);
    let (img, l) = image(&k, &kernel(), None, ROLLBACK);
    for (at, want) in [
        (l.sig.0 + 40, Refused::Signature { ed25519: false, mldsa65: true }),
        (l.sig.0 + 103, Refused::Signature { ed25519: false, mldsa65: true }),
        (l.sig.0 + 136, Refused::Signature { ed25519: true, mldsa65: false }),
        (l.sig.0 + l.sig.1 - 1, Refused::Signature { ed25519: true, mldsa65: false }),
    ] {
        let mut m = img.clone();
        m[at] ^= 0x01;
        assert_eq!(signed(&m, &anchors(&k)).unwrap_err(), want, "byte {at}");
    }
}

#[test]
fn the_bundle_must_name_the_trusted_signers() {
    let k = keys(5);
    let (img, l) = image(&k, &kernel(), None, ROLLBACK);
    for at in [l.sig.0, l.sig.0 + 7, l.sig.0 + 8, l.sig.0 + 39, l.sig.0 + 104, l.sig.0 + 135] {
        let mut m = img.clone();
        m[at] ^= 0x01;
        assert_eq!(signed(&m, &anchors(&k)).unwrap_err(), Refused::Signer, "byte {at}");
    }
}

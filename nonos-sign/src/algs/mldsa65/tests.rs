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

//! A failed draw from the system is refused, never turned into a key; a
//! signature draws nothing, so the same key and message sign to the same
//! bytes by either path (the trait and the manifest tools' dispatch), which
//! verify; and the zero mode signing uses never reaches a key pair, even
//! with both running at once.

use super::test_hooks::Forced;
use super::{ffi, guard::PQ, MlDsa65};
use crate::algs::traits::{Signer, Verifier};
use crate::algs::AlgId;
use crate::sign::{sign_with, verify_with};

/// The key pair the zero mode would make, for comparison.
fn zero_key() -> Vec<u8> {
    let _turn = PQ.lock().unwrap_or_else(|p| p.into_inner());
    let (mut pk, mut sk) = (vec![0u8; ffi::PUBLIC_KEY_BYTES], vec![0u8; ffi::SECRET_KEY_BYTES]);
    // SAFETY: `pk` and `sk` are allocated at PUBLIC_KEY_BYTES and
    // SECRET_KEY_BYTES, what the C writes; the zero mode is switched on and
    // off while PQ is held, so no other caller sees it.
    unsafe {
        ffi::NONOS_mldsa65_deterministic_random(1);
        ffi::PQCLEAN_MLDSA65_CLEAN_crypto_sign_keypair(pk.as_mut_ptr(), sk.as_mut_ptr());
        ffi::NONOS_mldsa65_deterministic_random(0);
    }
    pk
}

#[test]
fn a_failed_draw_refuses_the_key_and_never_reaches_a_signature() {
    let key = MlDsa65::keygen_random().unwrap();
    let forced = Forced::on();
    let (kp, sig) = (MlDsa65::keygen_random(), MlDsa65::sign(&key.seed, b"m"));
    drop(forced);
    assert!(kp.is_err(), "no key is made from a failed draw");
    assert!(sig.is_ok(), "a signature draws nothing");
    assert!(MlDsa65::keygen_random().is_ok(), "a later draw that works is used");
}

#[test]
fn a_manifest_signs_to_the_same_bytes_twice_by_either_path_and_verifies() {
    let key = MlDsa65::keygen_random().unwrap();
    let manifest = b"nonos manifest: a capsule's body as the seal signs it";
    let first = MlDsa65::sign(&key.seed, manifest).unwrap();
    assert_eq!(MlDsa65::sign(&key.seed, manifest).unwrap(), first);
    assert_eq!(sign_with(AlgId::MlDsa65, &key.seed, manifest).unwrap(), first, "one function");
    assert!(<MlDsa65 as Verifier>::verify(&key.pubkey, manifest, &first).unwrap());
    assert!(verify_with(AlgId::MlDsa65, &key.pubkey, manifest, &first).unwrap());
    assert!(!<MlDsa65 as Verifier>::verify(&key.pubkey, b"another body", &first).unwrap());
    assert_ne!(MlDsa65::sign(&key.seed, b"another body").unwrap(), first);
}

#[test]
fn the_zero_mode_never_reaches_a_key_pair() {
    let zero = zero_key();
    let key = MlDsa65::keygen_random().unwrap();
    let signer = std::thread::spawn(move || {
        (0..200).for_each(|_| assert!(MlDsa65::sign(&key.seed, b"m").is_ok()))
    });
    let made: Vec<_> = (0..40).map(|_| MlDsa65::keygen_random().unwrap().pubkey).collect();
    signer.join().unwrap();
    assert!(made.iter().all(|pk| *pk != zero));
    assert!(made.windows(2).all(|w| w[0] != w[1]));
}

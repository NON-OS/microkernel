// NONOS Operating System (AGPL-3.0-or-later)
//! The first stage is checked before anything is written: its SHA-256
//! against the one the person was given with the release, then a signature
//! over the whole of boot.bin (stage and carried kernel), both of Ed25519 and
//! ML-DSA-65 by the release keys the stage itself is built with (build.rs),
//! in the bundle layout of the kernel (nonos-apple-stage1/src/kernel_check.rs).
//! The signatures of the kernel cover only the kernel; a stage swapped in
//! around a signed kernel would boot whatever it chose, so the stage is
//! covered here too. Both signatures are checked, and only both admit.

use sha2::{Digest, Sha256};

#[cfg(not(test))]
#[allow(dead_code)]
pub mod trust {
    include!(concat!(env!("OUT_DIR"), "/keys_generated.rs"));
}

pub const BUNDLE_MAGIC: [u8; 8] = *b"NKRSIG2\0";
pub use crate::boot_object::message;

#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The SHA-256 given is not that of the object.
    Digest,
    /// The bundle is not the hybrid layout, or names other signers.
    Bundle,
    Signature {
        ed25519: bool,
        mldsa65: bool,
    },
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The id the loader gives an ML-DSA-65 key (kernel_check.rs).
pub fn mldsa65_id(key: &[u8; nonos_mldsa65::PUBLIC_LEN]) -> [u8; 32] {
    let mut h = blake3::Hasher::new_derive_key("NONOS:KEYID:MLDSA65:v1");
    h.update(key);
    *h.finalize().as_bytes()
}

pub struct Keys<'a> {
    pub ed25519: &'a [u8; 32],
    pub ed25519_id: &'a [u8; 32],
    pub mldsa65: &'a [u8; nonos_mldsa65::PUBLIC_LEN],
}

/// Keys held by value: those of the release, or a development build scratch
/// keys (dev_trust.rs).
pub struct Trust {
    pub ed25519: [u8; 32],
    pub ed25519_id: [u8; 32],
    pub mldsa65: Box<[u8; nonos_mldsa65::PUBLIC_LEN]>,
    /// Where the keys came from, for the log.
    pub source: String,
}

impl Trust {
    pub fn keys(&self) -> Keys<'_> {
        Keys { ed25519: &self.ed25519, ed25519_id: &self.ed25519_id, mldsa65: &self.mldsa65 }
    }
}

/// The release keys this build was made with (build.rs).
#[cfg(not(test))]
pub fn release_trust() -> Trust {
    Trust {
        ed25519: trust::NONOS_PUBLIC_KEY,
        ed25519_id: trust::NONOS_KEY_ID,
        mldsa65: Box::new(trust::NONOS_MLDSA65_PUBLIC_KEY),
        source: format!("the release keys, Ed25519 fingerprint {}", trust::KEY_FINGERPRINT),
    }
}

/// `object` admitted when `sha256` (hex, as published) is its digest and
/// `bundle` holds both signatures by `keys` over `message(object)`.
pub fn check(object: &[u8], sha256: &str, bundle: &[u8], keys: &Keys) -> Result<(), Refused> {
    if !sha256_hex(object).eq_ignore_ascii_case(sha256.trim()) {
        return Err(Refused::Digest);
    }
    let pq_len = nonos_mldsa65::SIG_LEN;
    if bundle.len() != 136 + pq_len
        || bundle[..8] != BUNDLE_MAGIC
        || bundle[8..40] != keys.ed25519_id[..]
        || bundle[104..136] != mldsa65_id(keys.mldsa65)
    {
        return Err(Refused::Bundle);
    }
    let m = message(object);
    let ed25519 = match ed25519_dalek::VerifyingKey::from_bytes(keys.ed25519) {
        Ok(k) => {
            let sig = ed25519_dalek::Signature::from_bytes(bundle[40..104].try_into().unwrap());
            k.verify_strict(&m, &sig).is_ok()
        }
        Err(_) => false,
    };
    let mldsa65 = <&[u8; nonos_mldsa65::SIG_LEN]>::try_from(&bundle[136..])
        .is_ok_and(|s| nonos_mldsa65::verify(keys.mldsa65, &m, s));
    if ed25519 && mldsa65 {
        Ok(())
    } else {
        Err(Refused::Signature { ed25519, mldsa65 })
    }
}

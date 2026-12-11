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

//! The signature of the kernel, checked as the UEFI loader checks it
//! (nonos-bootloader/src/kernel_verify): the image format code of the loader
//! reads the footer and its regions and refuses anything but BLAKE3 and the
//! Ed25519 + ML-DSA-65 pair; the bundle must name the two signers the stage
//! was built to trust; and both signatures must hold over the loader
//! message, the kernel BLAKE3 hash and its rollback index. Both are
//! checked whatever the other outcome, and only both admit.
//!
//! Where the stage is stricter: Ed25519 is checked with `verify_strict`,
//! which also refuses a small-order key or a non-canonical signature that
//! the plain check lets through. A signature made by sign-kernel passes
//! either way.
//!
//! The self-attestation proof is the next check of the stage (`stage::admit`);
//! this file only says whether the image carries one.

use crate::image_format::{validate_image, ImageValidationError};
use crate::signature_message::signed_kernel_message;

/// The layout of the signature bundle (nonos-bootloader signature_policy.rs).
pub const BUNDLE_MAGIC: [u8; 8] = *b"NKRSIG2\0";
const ED_ID: core::ops::Range<usize> = 8..40;
const ED_SIG: core::ops::Range<usize> = 40..104;
const PQ_ID: core::ops::Range<usize> = 104..136;
const PQ_SIG: core::ops::RangeFrom<usize> = 136..;

/// Whom the stage trusts to sign a kernel.
pub struct Anchors<'a> {
    pub ed25519: &'a [u8; 32],
    /// The id of the loader for that key: BLAKE3 derive_key over it.
    pub ed25519_id: &'a [u8; 32],
    pub mldsa65: &'a [u8; nonos_mldsa65::PUBLIC_LEN],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The footer, a region, or the algorithms are not what the loader takes.
    Image(ImageValidationError),
    /// The bundle names a signer the stage was not built to trust.
    Signer,
    /// One signature or both do not hold.
    Signature { ed25519: bool, mldsa65: bool },
}

/// A kernel image both trusted signers signed.
#[derive(Debug)]
pub struct Signed<'a> {
    /// The ELF the signatures cover.
    pub kernel: &'a [u8],
    /// The self-attestation trailer, when the footer says there is one.
    pub proof: Option<&'a [u8]>,
    pub hash: [u8; 32],
    pub rollback_index: u32,
    /// Private, so only `signed` below makes one.
    _sealed: (),
}

/// The id the loader gives an ML-DSA-65 key (crypto/mldsa65/key.rs).
pub fn mldsa65_id(key: &[u8; nonos_mldsa65::PUBLIC_LEN]) -> [u8; 32] {
    let mut h = blake3::Hasher::new_derive_key("NONOS:KEYID:MLDSA65:v1");
    h.update(key);
    *h.finalize().as_bytes()
}

/// Compare without stopping at the first difference.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn signed<'a>(image: &'a [u8], trust: &Anchors) -> Result<Signed<'a>, Refused> {
    let parsed = validate_image(image).map_err(Refused::Image)?;
    // validate_image held the bundle to the exact length of the hybrid.
    let sig = parsed.signature_bytes;
    let ids_ok = same(&sig[..8], &BUNDLE_MAGIC)
        & same(&sig[ED_ID], trust.ed25519_id)
        & same(&sig[PQ_ID], &mldsa65_id(trust.mldsa65));
    if !ids_ok {
        return Err(Refused::Signer);
    }
    let hash = *blake3::hash(parsed.kernel_bytes).as_bytes();
    let rollback_index = parsed.footer.rollback_index;
    let message = signed_kernel_message(&hash, rollback_index);
    let ed25519 = ed25519(trust.ed25519, &message, &sig[ED_SIG]);
    let mldsa65 = match <&[u8; nonos_mldsa65::SIG_LEN]>::try_from(&sig[PQ_SIG]) {
        Ok(s) => nonos_mldsa65::verify(trust.mldsa65, &message, s),
        Err(_) => false,
    };
    if !(ed25519 && mldsa65) {
        return Err(Refused::Signature { ed25519, mldsa65 });
    }
    Ok(Signed {
        kernel: parsed.kernel_bytes,
        proof: parsed.proof_bytes,
        hash,
        rollback_index,
        _sealed: (),
    })
}

fn ed25519(key: &[u8; 32], message: &[u8], sig: &[u8]) -> bool {
    let Ok(sig) = <[u8; 64]>::try_from(sig) else { return false };
    let Ok(key) = ed25519_dalek::VerifyingKey::from_bytes(key) else { return false };
    key.verify_strict(message, &ed25519_dalek::Signature::from_bytes(&sig)).is_ok()
}

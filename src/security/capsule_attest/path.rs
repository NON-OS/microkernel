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

//! The spawn gate. A capsule ships a v5 trailer (NZKPATH2): the eight siblings
//! from its leaf, bound to its slot, to the kernel policy root. The gate builds
//! the context of the leaf itself from the ELF it is about to run, the
//! capabilities it is about to grant and the policy epoch, rebuilds the leaf at
//! the slot the trailer names, folds the siblings and compares with the root
//! of the kernel, never one the trailer carries. Every input is public, so no
//! proof is checked; any other trailer is refused.

use super::error::AttestError;
use super::layout::POLICY_EPOCH;
use nonos_attest_path::{capsule_context, verify_v5, Kind, MAGIC_V5};
#[cfg(feature = "nonos-dev-attest")]
use {
    super::format::verify_attestation,
    super::layout::POLICY_TREE_DEPTH,
    nonos_attest_path::{parse_v4, root_words, verify},
    nox_verify::attest::{words, KIND_CAPSULE},
    nox_verify::statements::ATTEST,
};

/// Check the v5 trailer of a capsule against `policy`, for its measurement (the
/// BLAKE3 `digest` the gate took once, in serve units), its granted
/// capabilities and the epoch. The root is a parameter, so a capsule
/// built on this machine clears exactly the bar a shipped one does.
/*
 * The check is a pure function of the trailer, the measured digest, the
 * capabilities and the root, so an acceptance is remembered under all four
 * (admission_cache) and the same four bytes-for-bytes are answered again
 * without folding. Any change to the image changes the digest and misses.
 */
#[must_use = "a capsule must not be spawned unless its attestation verifies"]
pub(super) fn verify_against(
    trailer: &[u8],
    digest: &[u8; 32],
    granted_caps: u64,
    policy: &[u8; 32],
) -> Result<[u8; 32], AttestError> {
    use crate::security::admission_cache::{key, known, remember};
    let caps = granted_caps.to_le_bytes();
    let k = key(b"nonos.admission.attest.v1", &[trailer, digest, &caps, policy]);
    if known(&k) {
        return Ok(*digest);
    }
    let measured = check_against(trailer, digest, granted_caps, policy)?;
    remember(k);
    Ok(measured)
}

fn check_against(
    trailer: &[u8],
    digest: &[u8; 32],
    granted_caps: u64,
    policy: &[u8; 32],
) -> Result<[u8; 32], AttestError> {
    let ctx = capsule_context(digest, granted_caps, POLICY_EPOCH);
    if trailer.starts_with(&MAGIC_V5) {
        return if verify_v5(policy, Kind::Capsule, &ctx, trailer) {
            Ok(*digest)
        } else {
            Err(AttestError::Rejected)
        };
    }
    #[cfg(feature = "nonos-dev-attest")]
    if trailer.starts_with(&nonos_attest_path::MAGIC_V4) {
        return dev_v4(trailer, digest, &ctx, policy);
    }
    Err(AttestError::Malformed)
}

/*
 * A development tree enrolled before v5 still carries v4 trailers, the path
 * and a STARK proof. A development image takes them for one more week of
 * local trees; a release never does (nonos-release refuses the feature at
 * compile time, src/lib.rs). The path must fold to the kernel own root and
 * the proof verify over the words of that same context and root.
 */
#[cfg(feature = "nonos-dev-attest")]
fn dev_v4(
    trailer: &[u8],
    digest: &[u8; 32],
    ctx: &[u8],
    policy: &[u8; 32],
) -> Result<[u8; 32], AttestError> {
    let v =
        parse_v4(trailer, Kind::Capsule, ATTEST.max_proof_bytes).ok_or(AttestError::Malformed)?;
    if !verify(policy, POLICY_TREE_DEPTH, Kind::Capsule, ctx, v.path) {
        return Err(AttestError::Rejected);
    }
    let root = root_words(policy).ok_or(AttestError::RootUnavailable)?;
    let publics = words(root, ctx, KIND_CAPSULE).ok_or(AttestError::Rejected)?;
    verify_attestation(v.proof, &publics)?;
    Ok(*digest)
}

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

//! The spawn gate. A capsule ships a v4 trailer: the path from its leaf to the
//! kernel policy root, and a STARK proof of the same slot. The gate computes the
//! leaf context itself from the ELF it is about to run, the capabilities it is
//! about to grant and the policy epoch, folds the path, then checks the proof
//! over the words of the statement built from that same context. Both must hold, and
//! the trusted root is always the kernel, those of never the trailer.

use super::error::AttestError;
use super::layout::{POLICY_EPOCH, POLICY_TREE_DEPTH};
use nonos_attest_path::{capsule_context, parse_v4, root_words, verify, Kind};
use nox_verify::attest::{words, KIND_CAPSULE};
use nox_verify::statements::ATTEST;

/// Check the v4 trailer of a capsule against `policy`, for its measurement (the
/// BLAKE3 `digest` the gate took once, in serve units), its granted
/// capabilities and the epoch. The root is a parameter, so a capsule
/// built on this machine clears exactly the bar a shipped one does.
/*
 * The check is a pure function of the trailer, the measured digest, the
 * capabilities and the root, so an acceptance is remembered under all four
 * (admission_cache) and the same four bytes-for-bytes are answered again
 * without the STARK. Any change to the image changes the digest and misses.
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
    #[cfg(feature = "nonos-dev-attest")]
    if trailer.starts_with(&nonos_attest_path::MAGIC) {
        return dev_path(trailer, digest, granted_caps, policy);
    }
    let v =
        parse_v4(trailer, Kind::Capsule, ATTEST.max_proof_bytes).ok_or(AttestError::Malformed)?;
    let ctx = capsule_context(digest, granted_caps, POLICY_EPOCH);
    if !verify(policy, POLICY_TREE_DEPTH, Kind::Capsule, &ctx, v.path) {
        return Err(AttestError::Rejected);
    }
    let root = root_words(policy).ok_or(AttestError::RootUnavailable)?;
    let publics = words(root, &ctx, KIND_CAPSULE).ok_or(AttestError::Rejected)?;
    nox_verify::verify(&ATTEST, v.proof, &publics)
        .map_err(|r| AttestError::ProofRefused(r.code()))?;
    Ok(*digest)
}

/*
 * The capsules of a development image carry the path alone, with no STARK proof, so
 * a test image is enrolled in seconds instead of hours. Everything else is the
 * check above: the context is built here from the ELF about to run, the
 * capabilities about to be granted and the epoch, and the path must fold to
 * the root of the kernel. A capsule whose bytes, capabilities or slot differ is
 * refused exactly as a release refuses it. The nix build turns the feature on
 * only with the development policy of the loader (tools/nix/config.nix), and
 * nonos-release refuses it at compile time (src/lib.rs). nonos-production
 * takes it only beside nonos-dev-twin: the development twin takes this
 * path, and any other production pairing does not compile.
 */
#[cfg(feature = "nonos-dev-attest")]
fn dev_path(
    trailer: &[u8],
    digest: &[u8; 32],
    granted_caps: u64,
    policy: &[u8; 32],
) -> Result<[u8; 32], AttestError> {
    use core::sync::atomic::{AtomicBool, Ordering};
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::Relaxed) {
        crate::sys::serial::print(
            b"[ZK-ATTEST] development image: paths only, no STARK proofs, never a release\n",
        );
    }
    let ctx = capsule_context(digest, granted_caps, POLICY_EPOCH);
    if verify(policy, POLICY_TREE_DEPTH, Kind::Capsule, &ctx, trailer) {
        Ok(*digest)
    } else {
        Err(AttestError::Rejected)
    }
}

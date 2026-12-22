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

//! The spawn gate's attestation check: verify a capsule's trailer over its
//! measured image, vendor root first, then the enrolled developer roots.

use super::error::AttestError;
use super::image::MeasuredImage;
use super::proved::Proved;
use crate::security::dev_roots::{authority_for, enrolled_roots, Authority};

/// Gate a spawn on the attestation of the capsule, over the image it maps.
///
/// The vendor root is tried first and always. Only if that fails are enrolled
/// developer roots attempted, so a capsule that verifies under the shipped
/// policy is never attributed to a local key, and a local key can never
/// shadow the answer of the vendor.
///
/// Returns what was proved and who proved it, made from `image`. The caller
/// records both: a measurement without its authority is a claim that
/// something was verified without saying against what, which is the kind of
/// half-truth attestation exists to eliminate.
///
/// # Errors
///
/// The refusal of the vendor root when no root admits the trailer, or
/// `RootUnavailable` when the kernel holds no vendor root.
#[must_use = "a capsule must not be spawned unless its attestation verifies"]
pub fn verify_measured(
    trailer: &[u8],
    image: &MeasuredImage<'_>,
    granted_caps: u64,
) -> Result<Proved, AttestError> {
    let authority = vouched(trailer, image.digest(), granted_caps)?;
    Ok(Proved::of(image, authority))
}

/// Whether the gate would admit an image measured as `digest`, for a caller
/// that hashed it where it lies and starts nothing: no verdict is made.
///
/// # Errors
///
/// As `verify_measured`.
pub fn answer_digest(
    trailer: &[u8],
    digest: &[u8; 32],
    granted_caps: u64,
) -> Result<(), AttestError> {
    vouched(trailer, digest, granted_caps).map(|_| ())
}

fn vouched(trailer: &[u8], digest: &[u8; 32], granted_caps: u64) -> Result<Authority, AttestError> {
    let vendor = super::policy_root::root().ok_or(AttestError::RootUnavailable)?;
    let first = match super::against_root::vendor(trailer, digest, granted_caps, &vendor) {
        Ok(_) => return Ok(Authority::Vendor),
        Err(e) => e,
    };

    let (roots, n) = enrolled_roots();
    for root in roots.iter().take(n) {
        if super::against_root::enrolled(trailer, digest, granted_caps, root).is_ok() {
            /*
             * The slot is looked up rather than inferred from the loop index,
             * so the reported authority is the answer of the table and cannot
             * drift from it if the table is reordered.
             */
            return authority_for(root).ok_or(AttestError::Rejected);
        }
    }
    /*
     * No enrolled root admits it either. The refusal of the vendor root is the
     * one that says why, the path or root refusal with its own code.
     */
    Err(first)
}

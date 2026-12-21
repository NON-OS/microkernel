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

//! Capsule verification by root: `vendor` takes the v5 path trailer, bound
//! to its slot, that `path::verify_against` folds to the root, and `enrolled`
//! also takes the local-build tag of this machine. A v4 path-and-STARK
//! trailer opens only under `nonos-dev-attest`, never in a release.

use super::error::AttestError;

/// Verify a capsule against the root of the vendor. Only the path gate of
/// `path.rs` opens it, never a local-build tag: letting the trailer choose its
/// verifier would let a prover pick a weaker one for the root everything
/// shipped is measured under.
pub(super) fn vendor(
    trailer: &[u8],
    digest: &[u8; 32],
    granted_caps: u64,
    root: &[u8; 32],
) -> Result<[u8; 32], AttestError> {
    super::path::verify_against(trailer, digest, granted_caps, root)
}

/// Verify against a root a person enrolled on this machine: a developer
/// path tree, or the local root of this machine, whose tags only this kernel
/// can check.
pub(super) fn enrolled(
    trailer: &[u8],
    digest: &[u8; 32],
    granted_caps: u64,
    root: &[u8; 32],
) -> Result<[u8; 32], AttestError> {
    if trailer.starts_with(crate::security::local_build::MAGIC) {
        return crate::security::local_build::tag_admits(trailer, digest, granted_caps, root)
            .ok_or(AttestError::Rejected);
    }
    super::path::verify_against(trailer, digest, granted_caps, root)
}

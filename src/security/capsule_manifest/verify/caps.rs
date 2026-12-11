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

//! Manifest capability checks: `check_ceiling` against the certificate
//! ceiling, and `check_grant`, which admits a grant within the manifest and
//! returns the capabilities to install.

use super::super::error::ManifestVerifyError;
use super::super::schema::CapsuleManifest;
use super::caps_bits::{grant_within_manifest, install_caps, within_ceiling};

pub(super) fn check_ceiling(
    manifest: &CapsuleManifest,
    allowed_caps_ceiling: u64,
) -> Result<(), ManifestVerifyError> {
    if !within_ceiling(manifest.required_caps, manifest.optional_caps, allowed_caps_ceiling) {
        return Err(ManifestVerifyError::CapsExceedCeiling);
    }
    Ok(())
}

pub(super) fn check_grant(
    manifest: &CapsuleManifest,
    granted_caps: u64,
) -> Result<u64, ManifestVerifyError> {
    if !grant_within_manifest(manifest.required_caps, manifest.optional_caps, granted_caps) {
        return Err(ManifestVerifyError::GrantOutsideManifest);
    }
    Ok(install_caps(manifest.required_caps, manifest.optional_caps, granted_caps))
}

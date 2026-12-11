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

//! `check`: the certificate of the manifest id must equal the BLAKE3 hash of
//! the presented NONOS ID certificate bytes.

use super::super::error::ManifestVerifyError;
use super::super::schema::CapsuleManifest;
use crate::crypto::hash::blake3_hash;

pub(super) fn check(
    manifest: &CapsuleManifest,
    nonos_id_cert_bytes: &[u8],
) -> Result<(), ManifestVerifyError> {
    let cert_id = blake3_hash(nonos_id_cert_bytes);
    if cert_id != manifest.nonos_id_cert_id {
        return Err(ManifestVerifyError::NonosIdCertIdMismatch);
    }
    Ok(())
}

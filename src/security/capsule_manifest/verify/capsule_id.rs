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

//! `derive`: the capsule id, a BLAKE3 hash under a fixed v3 label over the
//! certificate id, payload hash, namespace and major version.

use super::super::schema::{CapsuleManifest, MANIFEST_SCHEMA_V3};
use crate::crypto::hash::blake3::Hasher;

pub(super) fn derive(manifest: &CapsuleManifest) -> [u8; 32] {
    let mut hasher = Hasher::new();
    hasher.update(b"nonos.capsule.id.v3");
    // Fixed at v3, the version ids were first derived under: adding the
    // peer list in v4 did not change the id of any capsule (INT-2026-001).
    hasher.update(&MANIFEST_SCHEMA_V3.to_be_bytes());
    hasher.update(&manifest.nonos_id_cert_id);
    hasher.update(&manifest.payload_hash);
    hasher.update(&[manifest.namespace_len]);
    hasher.update(&manifest.namespace[..manifest.namespace_len as usize]);
    hasher.update(&manifest.version.major.to_be_bytes());
    hasher.finalize()
}

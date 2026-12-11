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

//! Decode a complete manifest and identify the publisher signature boundary.

use super::super::cursor::Cursor;
use super::super::error::ManifestDecodeError;
use super::super::schema::{CapsuleManifest, MANIFEST_SCHEMA_VERSION};

use super::{endpoints, header, peers, publisher_sigs};

/// Decode one complete manifest and refuse trailing bytes.
pub fn decode(bytes: &[u8]) -> Result<CapsuleManifest, ManifestDecodeError> {
    decode_with_signed_region(bytes).map(|(manifest, _)| manifest)
}

/// Decode one manifest and return the bytes before its publisher signature count.
pub(crate) fn decode_with_signed_region(
    bytes: &[u8],
) -> Result<(CapsuleManifest, &[u8]), ManifestDecodeError> {
    let mut c = Cursor::new(bytes);
    let h = header::decode(&mut c)?;
    let endpoints_vec = endpoints::decode(&mut c)?;
    let ipc_peers = match h.schema_version {
        MANIFEST_SCHEMA_VERSION => Some(peers::decode(&mut c)?),
        _ => None,
    };
    let signed = bytes.get(..c.pos).ok_or(ManifestDecodeError::UnexpectedEof)?;
    let publisher_signatures = publisher_sigs::decode(&mut c)?;
    if c.pos != bytes.len() {
        return Err(ManifestDecodeError::TrailingBytes);
    }
    let manifest = CapsuleManifest {
        schema_version: h.schema_version,
        nonos_id_cert_id: h.nonos_id_cert_id,
        namespace: h.namespace,
        namespace_len: h.namespace_len,
        version: h.version,
        target_triple: h.target_triple,
        target_triple_len: h.target_triple_len,
        payload_hash: h.payload_hash,
        required_caps: h.required_caps,
        optional_caps: h.optional_caps,
        endpoints: endpoints_vec,
        ipc_peers,
        publisher_signatures,
    };
    Ok((manifest, signed))
}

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

//! Capsule manifests: the signed record of a capsule's name, endpoints,
//! peers and payload hash, with decode and verify.

mod cursor;
mod decode;
mod error;
mod schema;
mod verify;

pub use decode::decode;
pub use error::{ManifestDecodeError, ManifestVerifyError};
pub use schema::{
    CapsuleManifest, EndpointDecl, EndpointKind, PeerName, PublisherSignature, VerifiedManifest,
    Version, MANIFEST_SCHEMA_V3, MANIFEST_SCHEMA_VERSION, MAX_ENDPOINTS, MAX_ENDPOINT_NAME_LEN,
    MAX_IPC_PEERS, MAX_NAMESPACE_LEN, MAX_PUBLISHER_SIGNATURES, MAX_TARGET_TRIPLE_LEN,
    NONOS_ID_CERT_ID_LEN, PAYLOAD_HASH_LEN, PUBLISHER_KEY_ID_LEN,
};
pub use verify::{verify_with_publisher_measured, DeclaredEndpoint};

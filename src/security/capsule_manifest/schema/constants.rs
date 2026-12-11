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

//! Manifest schema constants: v4 and v3 schema versions, id, hash and key
//! id lengths, and the namespace, triple, endpoint, signature and IPC peer
//! limits.

/// The version the signer of this kernel writes: v3 with the IPC peer list.
pub const MANIFEST_SCHEMA_VERSION: u16 = 4;
/// The version before the peer list. Decoded as carrying no list, and
/// admitted at spawn only in a development build (INT-2026-001).
pub const MANIFEST_SCHEMA_V3: u16 = 3;
pub const NONOS_ID_CERT_ID_LEN: usize = 32;
pub const PAYLOAD_HASH_LEN: usize = 32;
pub const PUBLISHER_KEY_ID_LEN: usize = 16;
pub const MAX_NAMESPACE_LEN: usize = 96;
pub const MAX_TARGET_TRIPLE_LEN: usize = 64;
pub const MAX_ENDPOINTS: usize = 16;
pub const MAX_ENDPOINT_NAME_LEN: usize = 48;
pub const MAX_PUBLISHER_SIGNATURES: usize = 4;
/// The services one capsule may name as its IPC peers.
pub const MAX_IPC_PEERS: usize = 64;

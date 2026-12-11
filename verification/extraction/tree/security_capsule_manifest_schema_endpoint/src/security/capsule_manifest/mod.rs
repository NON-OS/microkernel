// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/capsule_manifest/` this crate reaches, each included by #[path].

pub mod schema;

pub use schema::{EndpointDecl, EndpointKind, MANIFEST_SCHEMA_VERSION, MAX_ENDPOINTS, MAX_ENDPOINT_NAME_LEN, MAX_NAMESPACE_LEN, MAX_PUBLISHER_SIGNATURES, MAX_TARGET_TRIPLE_LEN, NONOS_ID_CERT_ID_LEN, PAYLOAD_HASH_LEN, PUBLISHER_KEY_ID_LEN};

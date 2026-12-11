// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/attest_registry/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/attest_registry/authority.rs"]
pub mod authority;

#[path = "../../../../../../../src/security/attest_registry/entry.rs"]
pub mod entry;

#[path = "../../../../../../../src/security/attest_registry/namespace.rs"]
pub mod namespace;

#[path = "../../../../../../../src/security/attest_registry/table.rs"]
pub mod table;

pub use authority::authority_of;
pub use entry::AttestedCapsule;
pub use namespace::{bound_namespace_of, record_namespace};

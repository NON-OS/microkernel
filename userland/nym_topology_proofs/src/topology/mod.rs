// NONOS Operating System (AGPL-3.0-or-later)
//! The capsule node and role types, which the node reader builds.

#[path = "../../../capsule_net_nym/src/topology/tls_entry.rs"]
pub mod tls_entry;
#[path = "../../../capsule_net_nym/src/topology/types.rs"]
pub mod types;
pub use tls_entry::{TlsEntry, TLS_HOST_MAX};
pub use types::{Node, Role};

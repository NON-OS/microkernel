// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/dev_roots/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/dev_roots/release_rule.rs"]
pub mod release_rule;

#[path = "../../../../../../../src/security/dev_roots/seal_order.rs"]
pub mod seal_order;

#[path = "../../../../../../../src/security/dev_roots/table.rs"]
pub mod table;

pub use release_rule::{Pin, Refusal as ReleaseRefusal};
pub use table::MAX_DEV_ROOTS;

// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/sys/policy/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/sys/policy/field_id.rs"]
pub mod field_id;

pub use field_id::PolicyField;

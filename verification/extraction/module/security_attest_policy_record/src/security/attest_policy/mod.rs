// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/attest_policy/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/security/attest_policy/record.rs"]
pub mod record;

pub use record::{encode, Tree, CAPSULE_PATH_ROOT, KERNEL_CHECKED, RECORD_LEN, RECORD_VERSION};

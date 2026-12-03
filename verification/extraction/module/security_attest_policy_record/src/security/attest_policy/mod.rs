// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/security/attest_policy/record.rs"]
pub mod record;

pub use record::{encode, Tree, CAPSULE_PATH_ROOT, KERNEL_CHECKED, RECORD_LEN, RECORD_VERSION};

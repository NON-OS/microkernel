// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/thought/kv/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/thought/kv/fork.rs"]
pub mod fork;

#[path = "../../../../../../../src/thought/kv/types.rs"]
pub mod types;

pub use fork::fork;
pub use types::{Kv, KvError, PageId, Pool, MAX_SHARE};

// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/thought/kv/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/thought/kv/types.rs"]
pub mod types;

#[path = "../../../../../../../src/thought/kv/write.rs"]
pub mod write;

pub use types::{Kv, KvError, PageId, Pool, MAX_SHARE};
pub use write::{append, write, Write};

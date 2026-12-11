// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/userspace/init/prove_job/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/userspace/init/prove_job/ask.rs"]
pub mod ask;

pub(crate) use ask::{ask_for, Caller};

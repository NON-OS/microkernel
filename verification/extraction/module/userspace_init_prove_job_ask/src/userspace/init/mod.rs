// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/userspace/init/` this crate reaches, each included by #[path].

pub mod prove_job;

pub(crate) use prove_job::{ask_for as prove_job_ask, Caller as ProveCaller};

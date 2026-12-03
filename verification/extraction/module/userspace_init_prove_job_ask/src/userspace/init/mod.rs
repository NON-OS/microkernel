// NONOS Operating System (AGPL-3.0-or-later)

pub mod prove_job;

pub(crate) use prove_job::{ask_for as prove_job_ask, Caller as ProveCaller};

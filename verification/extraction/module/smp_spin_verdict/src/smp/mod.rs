// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/smp/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/smp/spin_verdict.rs"]
pub mod spin_verdict;

#[path = "../../../../../../src/smp/spin_watch.rs"]
pub mod spin_watch;

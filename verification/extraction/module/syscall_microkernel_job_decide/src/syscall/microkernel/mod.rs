// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/microkernel/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/syscall/microkernel/errnos.rs"]
pub mod errnos;

#[path = "../../../../../../../src/syscall/microkernel/job_decide.rs"]
pub mod job_decide;

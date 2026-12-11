// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/microkernel/` this crate reaches, each included by #[path].

pub mod data;

#[path = "../../../../../../../src/syscall/microkernel/errnos.rs"]
pub mod errnos;

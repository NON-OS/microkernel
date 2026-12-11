// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/dispatch/router/admin/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/syscall/dispatch/router/admin/errno.rs"]
pub mod errno;

pub mod policy_push;

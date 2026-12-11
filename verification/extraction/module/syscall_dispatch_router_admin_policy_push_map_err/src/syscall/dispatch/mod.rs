// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/dispatch/` this crate reaches, each included by #[path].

pub mod router;

pub(crate) use router::*;

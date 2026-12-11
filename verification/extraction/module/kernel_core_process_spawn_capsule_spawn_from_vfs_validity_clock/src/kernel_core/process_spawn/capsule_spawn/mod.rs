// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/kernel_core/process_spawn/capsule_spawn/` this crate reaches, each included by #[path].

pub mod from_vfs;

pub(crate) use from_vfs::validity_now_ms;

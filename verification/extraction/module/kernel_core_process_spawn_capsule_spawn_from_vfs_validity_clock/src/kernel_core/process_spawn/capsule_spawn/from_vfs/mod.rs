// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/kernel_core/process_spawn/capsule_spawn/from_vfs/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs"]
pub mod validity_clock;

pub(crate) use validity_clock::validity_now_ms;

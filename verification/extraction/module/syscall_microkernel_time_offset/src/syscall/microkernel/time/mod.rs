// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/microkernel/time/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/syscall/microkernel/time/offset.rs"]
pub mod offset;

pub use offset::{clamp_ok, compute_offset_ms};

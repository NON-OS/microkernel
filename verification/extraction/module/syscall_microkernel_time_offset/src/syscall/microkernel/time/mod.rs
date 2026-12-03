// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/syscall/microkernel/time/offset.rs"]
pub mod offset;

pub use offset::{clamp_ok, compute_offset_ms};

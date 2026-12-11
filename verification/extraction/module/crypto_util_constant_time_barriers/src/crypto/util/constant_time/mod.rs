// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/util/constant_time/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/util/constant_time/barriers.rs"]
pub mod barriers;

pub use barriers::{black_box, black_box_slice, compiler_fence, dummy_work, memory_fence, serialize_execution, time_constant_execute, volatile_read, volatile_write};

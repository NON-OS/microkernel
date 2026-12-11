// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/crypto/util/constant_time/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/crypto/util/constant_time/barriers.rs"]
pub mod barriers;

#[path = "../../../../../../../../src/crypto/util/constant_time/copy.rs"]
pub mod copy;

pub use barriers::{black_box, black_box_slice, compiler_fence, dummy_work, memory_fence, serialize_execution, time_constant_execute, volatile_read, volatile_write};
pub use copy::{ct_conditional_move, ct_conditional_swap, ct_conditional_swap_32, ct_copy, secure_erase, secure_zero, volatile_fill};

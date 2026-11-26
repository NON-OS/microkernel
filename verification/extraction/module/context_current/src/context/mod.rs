// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../src/context/current.rs"]
pub mod current;

#[path = "../../../../../../src/context/types.rs"]
pub mod types;

pub use current::{get_current_context, set_kernel_context, set_process_context};
pub use types::{ExecutionContext, KernelMode, ProcessContext};

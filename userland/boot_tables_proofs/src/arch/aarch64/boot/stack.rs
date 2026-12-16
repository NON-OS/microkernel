// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's stack bank, the image's per-CPU stacks the boot tables map
//! into the stack window; the stack switch and register reads are left out.

#[path = "../../../../../../src/arch/aarch64/boot/stack/state.rs"]
mod state;
#[path = "../../../../../../src/arch/aarch64/boot/stack/types.rs"]
mod types;

pub use state::{bank_base, MAX_CPUS};
pub use types::{KernelStack, KERNEL_STACK_SIZE};

/// The top of CPU `cpu`'s slot of the bank, where its stack starts before
/// the window exists.
pub fn bank_top(cpu: usize) -> Option<u64> {
    state::kernel_top(cpu)
}

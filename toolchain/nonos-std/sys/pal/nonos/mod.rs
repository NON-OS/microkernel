// NONOS std PAL bootstrap: a real time clock, a polling futex, and
// runtime hooks that own the main thread's TLS lifetime. The os stubs
// stay minimal until the kernel exposes an environment surface.
#![deny(unsafe_op_in_unsafe_fn)]

pub mod cwd;
pub mod futex;
pub mod os;
pub mod thread_regs;
pub mod trap;
pub mod time;
#[cfg(all(feature = "panic-unwind", not(test)))]
pub mod unwind;

mod common;
pub use common::*;

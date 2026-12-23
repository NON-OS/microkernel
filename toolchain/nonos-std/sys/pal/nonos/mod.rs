// NONOS std PAL bootstrap: a real time clock, a polling futex, and
// runtime hooks that own the main thread's TLS lifetime. The os stubs
// stay minimal until the kernel exposes an environment surface.
#![deny(unsafe_op_in_unsafe_fn)]

pub mod cwd;
pub mod errno;
pub mod fatal_line;
pub mod futex;
pub mod local_spawn;
pub mod os;
pub mod start_dir;
pub mod thread_regs;
pub mod time;
pub mod trap;
#[cfg(all(feature = "panic-unwind", not(test)))]
pub mod unwind;
pub mod waits;

mod common;
pub use common::*;

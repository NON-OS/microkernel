// NONOS Operating System (AGPL-3.0-or-later)
//! The platform layer the start of a program reads: the working directory,
//! the local spawn calls, and the trap, here the fake kernel.

#[path = "../../../../toolchain/nonos-std/sys/pal/nonos/cwd.rs"]
pub mod cwd;
#[path = "../../../../toolchain/nonos-std/sys/pal/nonos/errno.rs"]
pub mod errno;
#[path = "../../../../toolchain/nonos-std/sys/pal/nonos/local_spawn.rs"]
pub mod local_spawn;

pub(crate) use crate::fake_kernel as trap;

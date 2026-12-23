// NONOS Operating System (AGPL-3.0-or-later)
//! MkAppleHidRead whole, as the kernel builds it: the handler and the
//! reading end of the relay, over a user buffer, a caller and a relay lock
//! that a test sets.

pub mod lock;
#[cfg(test)]
mod tests;
pub mod user;

#[path = "../../../../src/syscall/microkernel/apple_hid_read.rs"]
pub mod apple_hid_read;
#[path = "../../../../src/syscall/microkernel/errnos.rs"]
pub mod errnos;
/// What a target with no Apple machine answers.
#[cfg(all(test, not(target_arch = "aarch64")))]
#[path = "../../../../src/arch/apple_hid.rs"]
mod other_arch;

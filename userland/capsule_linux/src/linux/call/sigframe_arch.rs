// NONOS Operating System (AGPL-3.0-or-later)
//! The signal frame of the architecture of this build, for delivery and
//! rt_sigreturn: x86-64 (sigframe_build, sigframe_read) or arm64
//! (sigframe_arm64). Delivery writes what `frame` returns, lowest address
//! last; rt_sigreturn reads `READ_LEN` bytes at the sp of the guest.

use alloc::vec::Vec;

use nonos_libc::ForeignRegs;

use super::sigframe::Entry;

/// The writes the frame of a handler takes, and the registers that enter it.
/// `None` when the stack cannot hold a frame.
#[cfg(target_arch = "x86_64")]
pub fn frame(regs: &ForeignRegs, e: &Entry) -> Option<(Vec<(u64, Vec<u8>)>, ForeignRegs)> {
    let (at, buf, into) = super::sigframe_build::build(regs, e)?;
    Some((alloc::vec![(at, buf)], into))
}

#[cfg(target_arch = "aarch64")]
pub fn frame(regs: &ForeignRegs, e: &Entry) -> Option<(Vec<(u64, Vec<u8>)>, ForeignRegs)> {
    let (record, rec, at, buf, into) = super::sigframe_arm64::build(regs, e)?;
    Some((alloc::vec![(record, rec.to_vec()), (at, buf)], into))
}

/// How much of the frame rt_sigreturn reads: through uc_sigmask on x86-64,
/// where the trampoline left rsp at the ucontext; through pstate on arm64,
/// where sp is the frame itself.
#[cfg(target_arch = "x86_64")]
pub const READ_LEN: usize = super::sigframe::SIGMASK_OFF + 8;
#[cfg(target_arch = "aarch64")]
pub const READ_LEN: usize = 128 + 176 + 8 + 34 * 8;

/// The registers, mask and uc_stack a returning frame carries.
pub fn back(bytes: &[u8]) -> Option<(ForeignRegs, u64, [u64; 3])> {
    #[cfg(target_arch = "aarch64")]
    use super::sigframe_arm64::{returned, returned_mask, returned_stack};
    #[cfg(target_arch = "x86_64")]
    use super::sigframe_read::{returned, returned_mask, returned_stack};
    Some((returned(bytes)?, returned_mask(bytes)?, returned_stack(bytes)?))
}

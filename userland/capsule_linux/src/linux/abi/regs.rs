// NONOS Operating System (AGPL-3.0-or-later)
//! Where the registers of a parked guest sit in the words the kernel hands over
//! (nonos_libc::ForeignRegs), per architecture, for the code that delivers
//! signals and restarts calls: the call number and result, its second and
//! fourth arguments, the stack and the resume point, and how far back a
//! restart moves the resume point to repeat the call instruction.

/// x86_64: r8..r15, rdi, rsi, rbp, rbx, rdx, rax, rcx, rsp, rip, rflags.
#[cfg(target_arch = "x86_64")]
mod at {
    /// rax holds the number on entry and the result on the way out.
    pub const NR: usize = 13;
    pub const RET: usize = 13;
    pub const ARG1: usize = 9; // rsi
    pub const ARG3: usize = 2; // r10
    pub const SP: usize = 15;
    pub const PC: usize = 16;
    /// `syscall` is 0F 05.
    pub const CALL_LEN: u64 = 2;
}

/// aarch64: x0 to x30, sp, pc, pstate.
#[cfg(target_arch = "aarch64")]
mod at {
    /// x8 holds the number, and keeps it; x0 the first argument, then the result.
    pub const NR: usize = 8;
    pub const RET: usize = 0;
    pub const ARG1: usize = 1;
    pub const ARG3: usize = 3;
    pub const SP: usize = 31;
    pub const PC: usize = 32;
    /// `svc #0` is one 4-byte instruction.
    pub const CALL_LEN: u64 = 4;
}

pub use at::{ARG1, ARG3, CALL_LEN, NR, PC, RET, SP};

/// The words in nonos_libc::ForeignRegs.
pub const WORDS: usize = core::mem::size_of::<nonos_libc::ForeignRegs>() / 8;

/// The call a parked guest made, by the x86_64 number the personality
/// serves: as it is on x86_64, translated on aarch64 (arm64.rs).
pub fn call_of(regs: &nonos_libc::ForeignRegs) -> u64 {
    #[cfg(target_arch = "aarch64")]
    return super::arm64::to_x86_64(regs[NR]).unwrap_or(u64::MAX);
    #[cfg(not(target_arch = "aarch64"))]
    regs[NR]
}

// NONOS backend for getrandom. The kernel exposes a CSPRNG through the CRND
// syscall (the tag "CRND", a buffer pointer and a length, in each
// architecture's call registers), the same source the std platform layer
// draws from, so a userspace capsule fills a buffer with one call and no
// OS-specific dependency.

use crate::Error;
use core::{convert::TryFrom, mem::MaybeUninit, num::NonZeroU32};

// The CRND syscall number, "CRND" packed little-endian into the low 32 bits.
const N_CRYPTO_RANDOM: i64 = {
    let b = *b"CRND";
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
};

/// The most CRND fills in one call; a longer request is refused with EINVAL.
const CHUNK: usize = 4096;

pub fn getrandom_inner(dest: &mut [MaybeUninit<u8>]) -> Result<(), Error> {
    for chunk in dest.chunks_mut(CHUNK) {
        // SAFETY: the kernel writes at most `chunk.len()` bytes into the
        // chunk, which is valid for that length.
        let rc = unsafe { crnd(chunk.as_mut_ptr() as u64, chunk.len() as u64) };
        // CRND answers the whole length or a negative errno; anything else
        // leaves bytes unfilled, which must never pass for random.
        if rc != chunk.len() as i64 {
            let code = u32::try_from(rc.wrapping_neg()).ok().and_then(NonZeroU32::new);
            return Err(match code {
                Some(errno) if rc < 0 => Error::from(errno),
                _ => Error::UNEXPECTED,
            });
        }
    }
    Ok(())
}

/// CRND on x86_64: the number in rax, the buffer and length in rdi and rsi;
/// the call clobbers rcx and r11.
#[cfg(target_arch = "x86_64")]
unsafe fn crnd(buf: u64, len: u64) -> i64 {
    let rc: i64;
    core::arch::asm!(
        "syscall",
        inout("rax") N_CRYPTO_RANDOM => rc,
        in("rdi") buf,
        in("rsi") len,
        out("rcx") _,
        out("r11") _,
    );
    rc
}

/// CRND on aarch64: `svc #0`, the number in x8, the buffer and length in x0
/// and x1, the answer in x0 (the kernel's handlers::svc).
#[cfg(target_arch = "aarch64")]
unsafe fn crnd(buf: u64, len: u64) -> i64 {
    let rc: i64;
    core::arch::asm!(
        "svc #0",
        inlateout("x0") buf => rc,
        in("x1") len,
        in("x8") N_CRYPTO_RANDOM as u64,
        options(nostack),
    );
    rc
}

/// CRND on riscv64: `ecall`, the number in a7, the buffer and length in a0
/// and a1, the answer in a0 (the kernel's handlers::syscall).
#[cfg(target_arch = "riscv64")]
unsafe fn crnd(buf: u64, len: u64) -> i64 {
    let rc: i64;
    core::arch::asm!(
        "ecall",
        inlateout("a0") buf => rc,
        in("a1") len,
        in("a7") N_CRYPTO_RANDOM as u64,
        options(nostack),
    );
    rc
}

//! NONOS backend: the kernel's CSPRNG through the CRND system call (the tag
//! "CRND", a buffer pointer and a length, in each architecture's call
//! registers), the source the std platform layer draws from. Added for NONOS
//! with the same call as getrandom-0.2.17/src/nonos.rs.
use crate::Error;
use core::mem::MaybeUninit;

pub use crate::util::{inner_u32, inner_u64};

// The CRND system call number, "CRND" packed little-endian.
const N_CRYPTO_RANDOM: u64 = u32::from_le_bytes(*b"CRND") as u64;

/// The most CRND fills in one call; a longer request is refused.
const CHUNK: usize = 4096;

pub fn fill_inner(dest: &mut [MaybeUninit<u8>]) -> Result<(), Error> {
    for chunk in dest.chunks_mut(CHUNK) {
        // SAFETY: the kernel writes at most `chunk.len()` bytes into the
        // chunk, which is valid for that length.
        let rc = unsafe { crnd(chunk.as_mut_ptr() as u64, chunk.len() as u64) };
        // CRND answers the whole length or a negative errno; anything else
        // leaves bytes unfilled, which must never pass for random.
        if rc != chunk.len() as i64 {
            return Err(if rc < 0 {
                Error::from_os_error(rc.unsigned_abs() as u32)
            } else {
                Error::UNEXPECTED
            });
        }
    }
    Ok(())
}

#[cfg(target_arch = "x86_64")]
unsafe fn crnd(buf: u64, len: u64) -> i64 {
    let rc: i64;
    core::arch::asm!(
        "syscall",
        inout("rax") N_CRYPTO_RANDOM as i64 => rc,
        in("rdi") buf,
        in("rsi") len,
        out("rcx") _,
        out("r11") _,
    );
    rc
}

#[cfg(target_arch = "aarch64")]
unsafe fn crnd(buf: u64, len: u64) -> i64 {
    let rc: i64;
    core::arch::asm!(
        "svc #0",
        inlateout("x0") buf => rc,
        in("x1") len,
        in("x8") N_CRYPTO_RANDOM,
        options(nostack),
    );
    rc
}

#[cfg(target_arch = "riscv64")]
unsafe fn crnd(buf: u64, len: u64) -> i64 {
    let rc: i64;
    core::arch::asm!(
        "ecall",
        inlateout("a0") buf => rc,
        in("a1") len,
        in("a7") N_CRYPTO_RANDOM,
        options(nostack),
    );
    rc
}

// NONOS backend for getrandom. The kernel exposes a CSPRNG through the CRND
// syscall (rax = the tag "CRND", rdi = buffer pointer, rsi = length), the same
// source the std platform layer draws from, so a userspace capsule fills a
// buffer with one call and no OS-specific dependency.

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
        let rc: i64;
        // SAFETY: the kernel writes at most `chunk.len()` bytes into the
        // chunk, which is valid for that length, and clobbers only the
        // syscall scratch registers.
        unsafe {
            core::arch::asm!(
                "syscall",
                inout("rax") N_CRYPTO_RANDOM => rc,
                in("rdi") chunk.as_mut_ptr() as u64,
                in("rsi") chunk.len() as u64,
                out("rcx") _,
                out("r11") _,
            );
        }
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

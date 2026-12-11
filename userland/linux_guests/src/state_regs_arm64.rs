// NONOS Operating System (AGPL-3.0-or-later)
//! One round on arm64: fill the thirty-two vector registers, make a syscall
//! that lets another process run, read them back. All in one asm block, so
//! nothing but the kernel touches them between the fill and the read.

use core::arch::asm;

/// sched_yield on arm64.
const SCHED_YIELD: u64 = 124;

/// v0..v31, 16 bytes each, back into `out`.
pub fn round_v(pattern: &[u8; 32], out: &mut [u8; 512]) {
    // SAFETY: `pattern` is 32 readable bytes, of which each load reads the
    // first 16; `out` is 512 writable ones, all 32 stores' worth. x9 and x10
    // are only addresses here, and svc preserves every register but x0. The
    // C ABI clobber leaves v8 to v15 callee-saved, so they are named too.
    unsafe {
        asm!(
            ".irp r,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
            "ldr q\\r, [x10]",
            ".endr",
            "mov x8, #{nr}",
            "svc #0",
            ".irp r,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
            "str q\\r, [x9], #16",
            ".endr",
            nr = const SCHED_YIELD,
            inout("x9") out.as_mut_ptr() => _,
            in("x10") pattern.as_ptr(),
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            clobber_abi("C"),
            options(nostack),
        );
    }
}

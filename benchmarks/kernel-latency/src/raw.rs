// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The Linux system calls the cases make and std does not offer as a
//! bare call: getpid with no libc cache in front of it, futex wait and
//! wake, the boot clock, pinning a thread to a CPU, and the power-off the
//! program asks for when it is the init of a guest. Raw, so the timed call
//! is the trap and nothing a libc adds. x86_64 only: the comparison machine
//! is x86_64, and an untested register convention for another
//! architecture would be a guess.

use core::arch::asm;
use core::sync::atomic::AtomicU32;

#[cfg(not(target_arch = "x86_64"))]
compile_error!("kernel_latency_linux makes its calls on x86_64 only");

const SYS_GETPID: u64 = 39;
const SYS_FUTEX: u64 = 202;
const SYS_REBOOT: u64 = 169;
const SYS_CLOCK_GETTIME: u64 = 228;
const SYS_SCHED_SETAFFINITY: u64 = 203;
const CLOCK_BOOTTIME: u64 = 7;
const FUTEX_WAIT_PRIVATE: u64 = 128;
const FUTEX_WAKE_PRIVATE: u64 = 129;
const EAGAIN: i64 = 11;
const EINTR: i64 = 4;

/// # Safety
/// `nr` and its arguments must form a call that writes no memory the caller
/// does not own; each pointer argument must stay valid for the call.
pub(crate) unsafe fn syscall4(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> i64 {
    let r: i64;
    // SAFETY: the Linux x86_64 convention: number in rax, arguments in rdi,
    // rsi, rdx, r10, result in rax; the trap clobbers rcx and r11. What the
    // call may touch is the contract of the caller above.
    unsafe {
        asm!("syscall", inlateout("rax") nr as i64 => r, in("rdi") a0, in("rsi") a1,
             in("rdx") a2, in("r10") a3, lateout("rcx") _, lateout("r11") _,
             options(nostack));
    }
    r
}

/// The pid, or a negative errno.
pub fn getpid() -> i64 {
    // SAFETY: getpid takes no argument and writes no memory.
    unsafe { syscall4(SYS_GETPID, 0, 0, 0, 0) }
}

/// Sleep while `word` holds `seen`. A changed word (EAGAIN) and a signal
/// (EINTR) are a return like a wake: the caller reads the word again.
pub fn futex_wait(word: &AtomicU32, seen: u32) -> Result<(), i64> {
    let at = word.as_ptr() as u64;
    // SAFETY: FUTEX_WAIT reads the aligned u32 behind `word`, which the
    // borrow keeps alive, and with no timeout reads no other memory.
    match unsafe { syscall4(SYS_FUTEX, at, FUTEX_WAIT_PRIVATE, u64::from(seen), 0) } {
        r if r >= 0 || r == -EAGAIN || r == -EINTR => Ok(()),
        r => Err(r),
    }
}

/// Wake one thread sleeping on `word`.
pub fn futex_wake(word: &AtomicU32) -> Result<(), i64> {
    let at = word.as_ptr() as u64;
    // SAFETY: FUTEX_WAKE uses the address of `word` as a key and touches no
    // memory.
    match unsafe { syscall4(SYS_FUTEX, at, FUTEX_WAKE_PRIVATE, 1, 0) } {
        r if r >= 0 => Ok(()),
        r => Err(r),
    }
}

/// Power the machine off; for the init of a guest, where an init that
/// returns panics the kernel. Returns only if the call is refused.
pub fn power_off() -> i64 {
    // SAFETY: reboot with its two magic words and LINUX_REBOOT_CMD_POWER_OFF
    // takes no pointer.
    unsafe { syscall4(SYS_REBOOT, 0xfee1_dead, 672_274_793, 0x4321_fedc, 0) }
}

/// Milliseconds on the boot clock of the kernel, or a negative errno.
pub fn boot_ms() -> i64 {
    let mut ts = [0i64; 2];
    // SAFETY: clock_gettime writes one struct timespec, two i64 on x86_64,
    // into `ts`, which lives across the call.
    let r = unsafe { syscall4(SYS_CLOCK_GETTIME, CLOCK_BOOTTIME, ts.as_mut_ptr() as u64, 0, 0) };
    if r < 0 {
        r
    } else {
        ts[0] * 1000 + ts[1] / 1_000_000
    }
}

/// Pin the calling thread to `cpu`, or the negative errno; a CPU the
/// machine lacks is refused by the kernel (EINVAL).
pub fn pin_to(cpu: usize) -> Result<(), i64> {
    let mut mask = [0u64; 16];
    *mask.get_mut(cpu / 64).ok_or(-22i64)? = 1 << (cpu % 64);
    // SAFETY: sched_setaffinity for this thread (pid 0) reads 128 bytes of
    // CPU mask from `mask`, which lives across the call.
    match unsafe { syscall4(SYS_SCHED_SETAFFINITY, 0, 128, mask.as_ptr() as u64, 0) } {
        0 => Ok(()),
        r => Err(r),
    }
}

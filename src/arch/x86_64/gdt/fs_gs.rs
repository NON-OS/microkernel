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

use crate::arch::x86_64::gdt::constants::*;
use core::arch::asm;

/// Writes `value` to the base MSR `msr`.
/// # Safety
/// Ring 0, and `msr` is FS_BASE, GS_BASE or KERNEL_GS_BASE. The caller
/// answers for what later `fs:`/`gs:` accesses find at the new base.
#[inline]
unsafe fn write_base(msr: u32, value: u64) {
    // SAFETY: the three base MSRs exist on every x86_64 CPU and the caller
    // runs at ring 0, so WRMSR does not fault for a canonical value; a
    // non-canonical one raises #GP, a fault and not undefined behaviour. The
    // write changes a register, no memory (nomem), and touches no stack or
    // flags.
    unsafe {
        asm!(
            "wrmsr",
            in("ecx") msr,
            in("eax") value as u32,
            in("edx") (value >> 32) as u32,
            options(nomem, nostack, preserves_flags)
        );
    }
}

/// Reads the base MSR `msr`.
/// # Safety
/// Ring 0, and `msr` is FS_BASE, GS_BASE or KERNEL_GS_BASE.
#[inline]
unsafe fn read_base(msr: u32) -> u64 {
    let low: u32;
    let high: u32;
    // SAFETY: the three base MSRs exist on every x86_64 CPU and the caller
    // runs at ring 0, so RDMSR does not fault; it reads a register into
    // EDX:EAX and touches no memory, stack or flags.
    unsafe {
        asm!(
            "rdmsr",
            in("ecx") msr,
            out("eax") low,
            out("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }
    ((high as u64) << 32) | (low as u64)
}

/// # Safety
/// Ring 0. `addr` is canonical, and every later `fs:` access until the next
/// write finds what it expects there (the current thread TLS block).
#[inline]
pub unsafe fn set_fs_base(addr: u64) {
    // SAFETY: ring 0 and the FS_BASE MSR, from the contract of this fn.
    unsafe { write_base(MSR_FS_BASE, addr) }
}

/// # Safety
/// Ring 0.
#[inline]
pub unsafe fn get_fs_base() -> u64 {
    // SAFETY: ring 0 and the FS_BASE MSR, from the contract of this fn.
    unsafe { read_base(MSR_FS_BASE) }
}

/// # Safety
/// Ring 0. `addr` is canonical, and every later `gs:` access until the next
/// write or SWAPGS finds what it expects there.
#[inline]
pub unsafe fn set_gs_base(addr: u64) {
    // SAFETY: ring 0 and the GS_BASE MSR, from the contract of this fn.
    unsafe { write_base(MSR_GS_BASE, addr) }
}

/// # Safety
/// Ring 0.
#[inline]
pub unsafe fn get_gs_base() -> u64 {
    // SAFETY: ring 0 and the GS_BASE MSR, from the contract of this fn.
    unsafe { read_base(MSR_GS_BASE) }
}

/// # Safety
/// Ring 0. `addr` is canonical and, once SWAPGS brings it into GS, points
/// at this CPU per-CPU data.
#[inline]
pub unsafe fn set_kernel_gs_base(addr: u64) {
    // SAFETY: ring 0 and the KERNEL_GS_BASE MSR, from the contract of this fn.
    unsafe { write_base(MSR_KERNEL_GS_BASE, addr) }
}

/// # Safety
/// Ring 0.
#[inline]
pub unsafe fn get_kernel_gs_base() -> u64 {
    // SAFETY: ring 0 and the KERNEL_GS_BASE MSR, from the contract of this fn.
    unsafe { read_base(MSR_KERNEL_GS_BASE) }
}

/// # Safety
/// Ring 0, and only at a syscall or interrupt entry or exit, where GS
/// changes between the user base and those of the kernel.
#[inline]
pub unsafe fn swapgs() {
    // SAFETY: SWAPGS exchanges GS_BASE with KERNEL_GS_BASE; it is legal at
    // ring 0 in 64-bit mode (the contract of this fn) and touches no memory,
    // stack or flags. Pairing it at entry and exit is that of the caller.
    unsafe { asm!("swapgs", options(nomem, nostack, preserves_flags)) }
}

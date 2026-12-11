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

//! `setup_syscall`: sets EFER.SCE, programs STAR with the kernel and
//! `sysret` user selector bases, LSTAR with the entry point and SFMASK with
//! the RFLAGS mask, then counts the setup.

use crate::arch::x86_64::gdt::constants::*;
use crate::arch::x86_64::gdt::state::SYSCALL_SETUPS;
use core::arch::asm;
use core::sync::atomic::Ordering;

/// # Safety
/// Entry point must be a valid syscall handler.
pub unsafe fn setup_syscall(entry_point: u64, rflags_mask: u64) {
    // SAFETY: EFER, STAR, LSTAR and SFMASK exist on every x86_64 CPU and are written at ring 0.
    // EFER only gains SCE; STAR names the GDT kernel and user selectors; LSTAR is the handler
    // the caller vouches of this fn for; SFMASK is the mask of the caller. The read-back serialises the EFER
    // change.
    unsafe {
        let efer_lo: u32;
        let efer_hi: u32;
        asm!(
            "rdmsr",
            in("ecx") MSR_EFER,
            out("eax") efer_lo,
            out("edx") efer_hi,
            options(nomem, nostack, preserves_flags)
        );

        let efer = ((efer_hi as u64) << 32) | (efer_lo as u64);
        let new_efer = efer | EFER_SCE;

        asm!(
            "wrmsr",
            in("ecx") MSR_EFER,
            in("eax") new_efer as u32,
            in("edx") (new_efer >> 32) as u32,
            options(nomem, nostack, preserves_flags)
        );

        // Serialise EFER.SCE so the next syscall instruction is
        // recognised. rdmsr is dispatch-serialising on x86_64.
        asm!(
            "rdmsr",
            in("ecx") MSR_EFER,
            out("eax") _,
            out("edx") _,
            options(nomem, nostack, preserves_flags)
        );

        let sysret_base = ((SEL_USER_DATA_RAW - 8) | 3) as u64;
        let star: u64 = (sysret_base << 48) | ((SEL_KERNEL_CODE_RAW as u64) << 32);
        asm!(
            "wrmsr",
            in("ecx") MSR_STAR,
            in("eax") star as u32,
            in("edx") (star >> 32) as u32,
            options(nomem, nostack, preserves_flags)
        );

        asm!(
            "wrmsr",
            in("ecx") MSR_LSTAR,
            in("eax") entry_point as u32,
            in("edx") (entry_point >> 32) as u32,
            options(nomem, nostack, preserves_flags)
        );

        asm!(
            "wrmsr",
            in("ecx") MSR_SFMASK,
            in("eax") rflags_mask as u32,
            in("edx") (rflags_mask >> 32) as u32,
            options(nomem, nostack, preserves_flags)
        );

        SYSCALL_SETUPS.fetch_add(1, Ordering::Relaxed);
    }
}

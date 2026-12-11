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

//! MDS buffer clearing: `VERW` on a memory operand, on a part whose CPUID
//! reports `MD_CLEAR`, before every return to user mode.

use core::sync::atomic::{AtomicBool, Ordering};

/*
 * Set once, by `enable_mitigations` on the boot CPU, from CPUID 7.EDX[10];
 * every CPU of a machine reports the same. The exit routines read it by name
 * (`verw.inc`, `verw_to_user!`) after the general registers are back, where
 * a Rust call can no longer go, and `mds_clear` reads it rather than run
 * CPUID, which traps to the hypervisor in a guest, on every syscall.
 */
#[no_mangle]
static NONOS_MD_CLEAR: AtomicBool = AtomicBool::new(false);

/// The operand of VERW: the kernel data selector, whose check succeeds and has
/// no side effect beyond the buffer clear.
#[no_mangle]
static NONOS_VERW_SEL: u16 = 0x10;

pub(super) fn set_md_clear(present: bool) {
    NONOS_MD_CLEAR.store(present, Ordering::Relaxed);
}

/*
 * The to-user VERW for a naked routine, as asm text: after the last general
 * register is restored and before iretq, so nothing the kernel touches
 * after it is left in the buffers. ZF is clobbered, and iretq reloads
 * RFLAGS from the frame. The same instructions as `VERW_TO_USER` in
 * `arch/x86_64/asm/verw.inc`.
 */
macro_rules! verw_to_user {
    () => {
        "cmp byte ptr [rip + NONOS_MD_CLEAR], 0\nje 37f\nverw word ptr [rip + NONOS_VERW_SEL]\n37:"
    };
}
pub(crate) use verw_to_user;

#[inline(always)]
pub fn mds_clear() {
    if NONOS_MD_CLEAR.load(Ordering::Relaxed) {
        // SAFETY: VERW with a memory operand reads one selector from a
        // static and changes only ZF; on a part with MD_CLEAR it also
        // overwrites the CPU store, fill and load-port buffers.
        unsafe {
            core::arch::asm!(
                "verw word ptr [{0}]",
                in(reg) &NONOS_VERW_SEL,
                options(nostack, readonly)
            );
        }
    }
}

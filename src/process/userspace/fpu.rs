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

//! The FPU area of a thread: every XSAVE component the boot CPU enabled on
//! x86_64, kept on the heap, and the clean state a fresh thread starts in.

use alloc::boxed::Box;

// The x86_64 area holds every XSAVE component the boot CPU enabled.
#[cfg(target_arch = "x86_64")]
const FPU_AREA: usize = crate::arch::x86_64::cpu::xstate::AREA;
#[cfg(not(target_arch = "x86_64"))]
const FPU_AREA: usize = 1024;

// Never on a stack: the area is 4 KiB and 64-byte aligned, and a kernel stack
// that held one per switch overflowed. `new` builds it on the heap, zeroed.
#[repr(C, align(64))]
pub struct FpuState {
    pub data: [u8; FPU_AREA],
}

impl FpuState {
    pub fn new() -> Box<Self> {
        // SAFETY: FpuState is plain bytes, so all zeros is a
        // valid value, and a zeroed area is also a clear XSAVE header.
        unsafe { Box::<Self>::new_zeroed().assume_init() }
    }

    #[inline(always)]
    pub fn save(&mut self) {
        // XSAVE over every component XCR0 enables when the boot CPU turned it
        // on, FXSAVE otherwise. The aarch64 register file is saved by
        // `arch::aarch64::fpu`, so this body is x86_64 only.
        #[cfg(target_arch = "x86_64")]
        // SAFETY: `data` is AREA bytes, 64-byte aligned by
        // repr(align(64)), and `record_boot` keeps the enabled components within
        // AREA. The area is zeroed when made, so the XSAVE header starts clear.
        unsafe {
            if crate::arch::x86_64::cpu::xstate::uses_xsave() {
                core::arch::asm!("xsave64 [{}]", in(reg) self.data.as_mut_ptr(),
                    in("eax") u32::MAX, in("edx") u32::MAX, options(nostack, preserves_flags));
            } else {
                core::arch::asm!("fxsave64 [{}]", in(reg) self.data.as_mut_ptr(),
                    options(nostack, preserves_flags));
            }
        }
    }

    #[inline(always)]
    pub fn restore(&self) {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: reads back an area `save` wrote on a CPU
        // with the same XCR0, which `mirror_on_ap` guarantees for every CPU.
        unsafe {
            if crate::arch::x86_64::cpu::xstate::uses_xsave() {
                core::arch::asm!("xrstor64 [{}]", in(reg) self.data.as_ptr(),
                    in("eax") u32::MAX, in("edx") u32::MAX, options(nostack, preserves_flags));
            } else {
                core::arch::asm!("fxrstor64 [{}]", in(reg) self.data.as_ptr(),
                    options(nostack, preserves_flags));
            }
        }
    }

    /// The unit of a new thread: every register zero, FCW 0x037F, MXCSR 0x1F80.
    /// FNINIT and LDMXCSR alone left xmm and the ymm upper halves holding the
    /// the values of last thread, which the state suite read from a sibling.
    #[inline(always)]
    pub fn init() {
        CLEAN.restore();
    }
}

/// The initial state, as an area to restore: control words set, registers
/// zero, and an XSAVE header whose empty XSTATE_BV puts every component the
/// area covers in its initial configuration. MXCSR is 0x1F80, every SIMD
/// exception masked: an all-zero area would unmask them all.
static CLEAN: FpuState = FpuState::clean();

impl FpuState {
    const fn clean() -> Self {
        let mut data = [0u8; FPU_AREA];
        data[0] = 0x7F;
        data[1] = 0x03;
        data[24] = 0x80;
        data[25] = 0x1F;
        Self { data }
    }
}

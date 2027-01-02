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

//! The wait of a secondary core. First it leaves what it reads of itself for
//! the booting core to say (stage/core_lines.rs): iBoot set the booting core
//! up, and a core leaving reset need not find the same. Then it spins on its
//! slot until the kernel writes an entry there, and clears the slot as it
//! goes, so that the kernel can tell a core that took its release from one
//! that never saw it. It reads
//! what the booting core reads, and writes only what that one writes: SPRR,
//! turned off while the MMU is off.

use core::arch::global_asm;

use crate::core_state::{CoreState, WORDS};
use crate::CORES;

/// What each core read of itself, by its place in the list of the machine.
#[no_mangle]
pub(crate) static mut STAGE1_CORES: [CoreState; CORES] = [CoreState::UNSAID; CORES];

global_asm!(
    r#"
    .macro keep_range lwr, upr, ctl
    mrs     x5, \lwr
    mrs     x7, \upr
    mrs     x8, \ctl
    stp     x5, x7, [x6], #16
    str     x8, [x6], #8
    .endm

    .section .text.entry_wait, "ax"
    /* x2 the index of the core. The words in the order of core_state.rs. */
    .global stage1_wait
stage1_wait:
    adrp    x4, STAGE1_CORES
    add     x4, x4, :lo12:STAGE1_CORES
    mov     x5, #{size}
    madd    x4, x2, x5, x4
    mrs     x5, CurrentEL
    str     x5, [x4, #8]
    cmp     x5, #(2 << 2)
    b.ne    1f
    mrs     x5, sctlr_el2
    mrs     x6, hcr_el2
    stp     x5, x6, [x4, #16]
    mrs     x5, vmpidr_el2
    str     x5, [x4, #32]
    mrs     x5, midr_el1
    ubfx    x5, x5, #24, #8
    cmp     x5, #0x61                   /* Apple: the ranges are there */
    b.ne    1f
    add     x6, x4, #40
    keep_range s3_0_c11_c0_0, s3_0_c11_c0_1, s3_0_c11_c1_4
    keep_range s3_0_c11_c0_2, s3_0_c11_c0_3, s3_0_c11_c1_5
    keep_range s3_0_c11_c2_2, s3_0_c11_c2_3, s3_0_c11_c5_2
    keep_range s3_0_c11_c2_4, s3_0_c11_c2_5, s3_0_c11_c5_3
    keep_range s3_0_c11_c2_6, s3_0_c11_c2_7, s3_0_c11_c5_4
    keep_range s3_0_c11_c3_0, s3_0_c11_c3_1, s3_0_c11_c5_5
    mrs     x5, s3_6_c15_c1_0           /* SPRR, off as stage/regs.rs does: */
    tbz     x5, #0, 3f                  /* only when it is on */
    tbnz    x5, #1, 3f                  /* and not locked */
    msr     s3_6_c15_c1_0, xzr
    isb
3:  mrs     x7, s3_6_c15_c1_0
    mrs     x8, s3_6_c15_c1_2           /* GXF */
    stp     x5, x7, [x6], #16
    str     x8, [x6]
1:  dsb     sy
    mov     x5, #1
    str     x5, [x4]
    dsb     sy

    adrp    x4, STAGE1_SPIN
    add     x4, x4, :lo12:STAGE1_SPIN
    add     x4, x4, x2, lsl #3
2:  wfe
    ldr     x5, [x4]
    cbz     x5, 2b
    str     xzr, [x4]
    dsb     sy
    mov     x0, #0
    br      x5
"#,
    size = const 8 * WORDS,
);

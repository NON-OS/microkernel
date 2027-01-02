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

//! The vectors of a secondary core while it is in the stage. It has no stack
//! and the panel is not its own, so it leaves the exception in its words,
//! where the booting core finds it (core_state.rs), and waits for ever.

use core::arch::global_asm;

use crate::core_state::{FAULTED, WORDS};
use crate::CORES;

global_asm!(
    r#"
    .section .text.entry_fault, "ax"
    .balign 2048
    .global stage1_core_vectors
stage1_core_vectors:
    .rept 16
    .balign 0x80
    b       1f
    .endr
1:  mrs     x0, mpidr_el1
    and     x0, x0, #0xffff
    adrp    x1, STAGE1_MPIDRS
    add     x1, x1, :lo12:STAGE1_MPIDRS
    adrp    x4, STAGE1_CORES
    add     x4, x4, :lo12:STAGE1_CORES
    mov     x2, #{cores}
2:  ldr     x3, [x1], #8
    cmp     x3, x0
    b.eq    3f
    add     x4, x4, #{size}
    subs    x2, x2, #1
    b.ne    2b
    b       stage1_park
3:  mrs     x5, esr_el2
    mrs     x6, elr_el2
    mrs     x7, far_el2
    stp     x5, x6, [x4, #8]
    str     x7, [x4, #24]
    dsb     sy
    mov     x5, #{faulted}
    str     x5, [x4]
    dsb     sy
    b       stage1_park
"#,
    cores = const CORES,
    size = const 8 * WORDS,
    faulted = const FAULTED,
);

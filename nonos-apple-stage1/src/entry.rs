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

//! The entry code: the exception vectors, the start of the booting core, the
//! secondary cores' wait on the spin table, and the memory each of them
//! uses.

use core::arch::global_asm;

use crate::{CORES, STACK};

global_asm!(
    r#"
    .section .vectors, "ax"
    .balign 2048
    .global _vectors
_vectors:
    /* Entry 0 is where a secondary core leaves reset (RVBAR); it is also
     * EL2's synchronous vector for SP_EL0, which the stage never uses. */
    b       stage1_secondary
    .rept 15
    .balign 0x80
    b       stage1_park
    .endr
    .balign 0x80

    .section .text.entry, "ax"
    .global _start
_start:
    /* The booting core: x0 the boot arguments, the image wherever it is. */
    mov     x19, x0
    adr     x20, _vectors
    msr     daifset, #0xf
    adrp    x1, STAGE1_STACKS
    add     x1, x1, :lo12:STAGE1_STACKS
    mov     x2, #{stack}
    add     sp, x1, x2
    msr     vbar_el2, x20
    isb
    adrp    x0, __rela_start
    add     x0, x0, :lo12:__rela_start
    adrp    x1, __rela_end
    add     x1, x1, :lo12:__rela_end
    mov     x2, x20
    adrp    x3, __load_end
    add     x3, x3, :lo12:__load_end
    sub     x3, x3, x20
    bl      stage1_relocate
    cbnz    x0, stage1_park
    adrp    x0, __bss_start
    add     x0, x0, :lo12:__bss_start
    adrp    x1, __bss_end
    add     x1, x1, :lo12:__bss_end
1:  cmp     x0, x1
    b.hs    2f
    str     xzr, [x0], #8
    b       1b
2:  mov     x0, x19
    mov     x1, x20
    bl      stage1_main
    b       stage1_park

    /* A secondary core: find its index by MPIDR in the table the booting
     * core filled, say it is up, then wait on its spin slot until the kernel
     * writes an entry there. A core the table does not hold parks. */
    .global stage1_secondary
stage1_secondary:
    msr     daifset, #0xf
    mrs     x0, mpidr_el1
    and     x0, x0, #0xffffff
    adrp    x1, STAGE1_MPIDRS
    add     x1, x1, :lo12:STAGE1_MPIDRS
    mov     x2, #0
3:  ldr     x3, [x1, x2, lsl #3]
    cmp     x3, x0
    b.eq    4f
    add     x2, x2, #1
    cmp     x2, #{cores}
    b.lo    3b
    b       stage1_park
4:  adrp    x4, STAGE1_CHECKIN
    add     x4, x4, :lo12:STAGE1_CHECKIN
    mov     x5, #1
    str     x5, [x4, x2, lsl #3]
    dsb     sy
    sev
    adrp    x4, STAGE1_SPIN
    add     x4, x4, :lo12:STAGE1_SPIN
    add     x4, x4, x2, lsl #3
5:  wfe
    ldr     x5, [x4]
    cbz     x5, 5b
    mov     x0, #0
    br      x5

    .global stage1_park
stage1_park:
    msr     daifset, #0xf
6:  wfe
    b       6b
"#,
    stack = const STACK,
    cores = const CORES,
);

/// The stack of the booting core. Secondary cores need none: they only spin.
#[no_mangle]
pub static mut STAGE1_STACKS: [[u8; STACK]; 1] = [[0; STACK]; 1];
/// The MPIDR affinity of each core, by its place in the list of the machine.
#[no_mangle]
pub(crate) static mut STAGE1_MPIDRS: [u64; CORES] = [u64::MAX; CORES];
/// Set by each secondary as it reaches its spin slot.
#[no_mangle]
pub(crate) static mut STAGE1_CHECKIN: [u64; CORES] = [0; CORES];
/// The spin table the tree names of the kernel: core `i` waits on slot `i`.
#[no_mangle]
pub(crate) static mut STAGE1_SPIN: [u64; CORES] = [0; CORES];

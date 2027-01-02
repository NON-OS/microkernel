/* Vectors of a secondary from its entry until it has the kernel's own
 * (start.S), and of its EL2 after that. An exception there has no stack and
 * no console to use, and without them it would go wherever VBAR holds, so
 * it leaves its syndrome in the record of the CPU and the CPU waits for ever.
 * The address is the one the image was loaded at: the MMU is off, or the
 * one-to-one map still stands. */

#include "start_step.h"

.section .text._aarch64_start_vectors, "ax", %progbits
.balign 2048
.globl _aarch64_start_vectors
.type  _aarch64_start_vectors, %function

_aarch64_start_vectors:
    .rept 16
    .balign 0x80
    b       .L_start_fault
    .endr

.L_start_fault:
    mrs     x9, CurrentEL
    cmp     x9, #(2 << 2)
    b.ne    1f
    /* At EL2 x13 may be the kernel's or a program's by now. */
    START_FIND_RECORD
    mov     x9, #2
    mrs     x10, esr_el2
    mrs     x11, elr_el2
    mrs     x12, far_el2
    b       2f
1:  mov     x9, #1
    mrs     x10, esr_el1
    mrs     x11, elr_el1
    mrs     x12, far_el1
2:  cbz     x13, 3f
    stp     x9, x10, [x13, #START_LEVEL]
    stp     x11, x12, [x13, #(START_ESR + 8)]
    dc      civac, x13
    dsb     sy
3:  msr     daifset, #0xf
4:  wfe
    b       4b

.size _aarch64_start_vectors, . - _aarch64_start_vectors

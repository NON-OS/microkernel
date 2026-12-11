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

//! What a spare core runs to try one MMU setting for the booting core: a
//! setting that hangs costs that core, not the boot. Sent through its spin
//! slot, it loads HCR, MAIR, TCR and TTBR0 from `STAGE1_PROBE`, sets the
//! SCTLR bits, says it ran (state 1), turns them off again, says so (state
//! 2) and waits on its slot again. A fault turns the MMU off, keeps ESR,
//! FAR and ELR (state 3) and parks the core.

/// ttbr, tcr, mair, bits, state, esr, far, elr, hcr, sctlr before.
#[repr(C, align(64))]
pub(super) struct Probe(pub [u64; 10]);
#[no_mangle]
pub(super) static mut STAGE1_PROBE: Probe = Probe([0; 10]);

core::arch::global_asm!(
    r#"
    .section .text.probe, "ax"
    .global stage1_probe
stage1_probe:
    str     xzr, [x4]
    adrp    x1, STAGE1_PROBE
    add     x1, x1, :lo12:STAGE1_PROBE
    adr     x9, 7f
    msr     vbar_el2, x9
    ldp     x5, x6, [x1]
    ldp     x7, x8, [x1, #16]
    ldr     x9, [x1, #64]
    msr     hcr_el2, x9
    tlbi    alle2
    dsb     ish
    isb
    msr     mair_el2, x7
    msr     tcr_el2, x6
    msr     ttbr0_el2, x5
    isb
    mrs     x10, sctlr_el2
    str     x10, [x1, #72]
    orr     x11, x10, x8
    msr     sctlr_el2, x11
    isb
    mov     x9, #1
    str     x9, [x1, #32]
    dc      civac, x1
    dsb     sy
    msr     sctlr_el2, x10
    isb
    ic      iallu
    tlbi    alle2
    dsb     sy
    isb
    mov     x9, #2
    str     x9, [x1, #32]
    dsb     sy
    sev
    adr     x9, _vectors
    msr     vbar_el2, x9
    isb
    b       stage1_secondary

    .balign 2048
7:
    .rept 16
    .balign 0x80
    b       stage1_probe_fault
    .endr
stage1_probe_fault:
    mrs     x10, sctlr_el2
    bic     x10, x10, #1
    bic     x10, x10, #4
    msr     sctlr_el2, x10
    isb
    adrp    x1, STAGE1_PROBE
    add     x1, x1, :lo12:STAGE1_PROBE
    mrs     x9, esr_el2
    mrs     x10, far_el2
    stp     x9, x10, [x1, #40]
    mrs     x9, elr_el2
    str     x9, [x1, #56]
    mov     x9, #3
    str     x9, [x1, #32]
    dsb     sy
    sev
8:  wfe
    b       8b
"#
);

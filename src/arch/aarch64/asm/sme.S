/* aarch64 SME state: the streaming Z and P registers, the ZA array and
 * ZT0, each moved whole to or from a save area laid out as
 * fpu/sme_layout.rs lays it out. x0 = the start of that part, 16-aligned.
 * The caller must have CPACR_EL1.SMEN (and FPEN) granting EL1 access;
 * the Z and P moves need PSTATE.SM, the ZA and ZT0 moves PSTATE.ZA.
 * The kernel itself never enters streaming mode or turns ZA on but here
 * and in the proof, so the state of a task survives every kernel entry. */
.arch armv9-a
.arch_extension sme2

.macro fn name
.section .text.\name, "ax", %progbits
.balign 16
.globl \name
.type  \name, %function
\name:
    hint    #34                         /* BTI c: a landing pad (FEAT_BTI) */
.endm

fn aarch64_sme_store_zp
    str     z0, [x0, #0, mul vl]
    str     z1, [x0, #1, mul vl]
    str     z2, [x0, #2, mul vl]
    str     z3, [x0, #3, mul vl]
    str     z4, [x0, #4, mul vl]
    str     z5, [x0, #5, mul vl]
    str     z6, [x0, #6, mul vl]
    str     z7, [x0, #7, mul vl]
    str     z8, [x0, #8, mul vl]
    str     z9, [x0, #9, mul vl]
    str     z10, [x0, #10, mul vl]
    str     z11, [x0, #11, mul vl]
    str     z12, [x0, #12, mul vl]
    str     z13, [x0, #13, mul vl]
    str     z14, [x0, #14, mul vl]
    str     z15, [x0, #15, mul vl]
    str     z16, [x0, #16, mul vl]
    str     z17, [x0, #17, mul vl]
    str     z18, [x0, #18, mul vl]
    str     z19, [x0, #19, mul vl]
    str     z20, [x0, #20, mul vl]
    str     z21, [x0, #21, mul vl]
    str     z22, [x0, #22, mul vl]
    str     z23, [x0, #23, mul vl]
    str     z24, [x0, #24, mul vl]
    str     z25, [x0, #25, mul vl]
    str     z26, [x0, #26, mul vl]
    str     z27, [x0, #27, mul vl]
    str     z28, [x0, #28, mul vl]
    str     z29, [x0, #29, mul vl]
    str     z30, [x0, #30, mul vl]
    str     z31, [x0, #31, mul vl]
    rdsvl   x9, #1                      /* P follows the 32 Z registers */
    lsl     x9, x9, #5
    add     x1, x0, x9
    str     p0, [x1, #0, mul vl]
    str     p1, [x1, #1, mul vl]
    str     p2, [x1, #2, mul vl]
    str     p3, [x1, #3, mul vl]
    str     p4, [x1, #4, mul vl]
    str     p5, [x1, #5, mul vl]
    str     p6, [x1, #6, mul vl]
    str     p7, [x1, #7, mul vl]
    str     p8, [x1, #8, mul vl]
    str     p9, [x1, #9, mul vl]
    str     p10, [x1, #10, mul vl]
    str     p11, [x1, #11, mul vl]
    str     p12, [x1, #12, mul vl]
    str     p13, [x1, #13, mul vl]
    str     p14, [x1, #14, mul vl]
    str     p15, [x1, #15, mul vl]
    ret
.size aarch64_sme_store_zp, . - aarch64_sme_store_zp

fn aarch64_sme_store_za
    rdsvl   x9, #1                      /* SVL rows of SVL bytes */
    mov     w12, #0
1:  str     za[w12, 0], [x0]
    add     x0, x0, x9
    add     w12, w12, #1
    cmp     w12, w9
    b.lo    1b
    ret
.size aarch64_sme_store_za, . - aarch64_sme_store_za

fn aarch64_sme_store_zt0
    str     zt0, [x0]
    ret
.size aarch64_sme_store_zt0, . - aarch64_sme_store_zt0

fn aarch64_sme_load_zp
    ldr     z0, [x0, #0, mul vl]
    ldr     z1, [x0, #1, mul vl]
    ldr     z2, [x0, #2, mul vl]
    ldr     z3, [x0, #3, mul vl]
    ldr     z4, [x0, #4, mul vl]
    ldr     z5, [x0, #5, mul vl]
    ldr     z6, [x0, #6, mul vl]
    ldr     z7, [x0, #7, mul vl]
    ldr     z8, [x0, #8, mul vl]
    ldr     z9, [x0, #9, mul vl]
    ldr     z10, [x0, #10, mul vl]
    ldr     z11, [x0, #11, mul vl]
    ldr     z12, [x0, #12, mul vl]
    ldr     z13, [x0, #13, mul vl]
    ldr     z14, [x0, #14, mul vl]
    ldr     z15, [x0, #15, mul vl]
    ldr     z16, [x0, #16, mul vl]
    ldr     z17, [x0, #17, mul vl]
    ldr     z18, [x0, #18, mul vl]
    ldr     z19, [x0, #19, mul vl]
    ldr     z20, [x0, #20, mul vl]
    ldr     z21, [x0, #21, mul vl]
    ldr     z22, [x0, #22, mul vl]
    ldr     z23, [x0, #23, mul vl]
    ldr     z24, [x0, #24, mul vl]
    ldr     z25, [x0, #25, mul vl]
    ldr     z26, [x0, #26, mul vl]
    ldr     z27, [x0, #27, mul vl]
    ldr     z28, [x0, #28, mul vl]
    ldr     z29, [x0, #29, mul vl]
    ldr     z30, [x0, #30, mul vl]
    ldr     z31, [x0, #31, mul vl]
    rdsvl   x9, #1                      /* P follows the 32 Z registers */
    lsl     x9, x9, #5
    add     x1, x0, x9
    ldr     p0, [x1, #0, mul vl]
    ldr     p1, [x1, #1, mul vl]
    ldr     p2, [x1, #2, mul vl]
    ldr     p3, [x1, #3, mul vl]
    ldr     p4, [x1, #4, mul vl]
    ldr     p5, [x1, #5, mul vl]
    ldr     p6, [x1, #6, mul vl]
    ldr     p7, [x1, #7, mul vl]
    ldr     p8, [x1, #8, mul vl]
    ldr     p9, [x1, #9, mul vl]
    ldr     p10, [x1, #10, mul vl]
    ldr     p11, [x1, #11, mul vl]
    ldr     p12, [x1, #12, mul vl]
    ldr     p13, [x1, #13, mul vl]
    ldr     p14, [x1, #14, mul vl]
    ldr     p15, [x1, #15, mul vl]
    ret
.size aarch64_sme_load_zp, . - aarch64_sme_load_zp

fn aarch64_sme_load_za
    rdsvl   x9, #1                      /* SVL rows of SVL bytes */
    mov     w12, #0
1:  ldr     za[w12, 0], [x0]
    add     x0, x0, x9
    add     w12, w12, #1
    cmp     w12, w9
    b.lo    1b
    ret
.size aarch64_sme_load_za, . - aarch64_sme_load_za

fn aarch64_sme_load_zt0
    ldr     zt0, [x0]
    ret
.size aarch64_sme_load_zt0, . - aarch64_sme_load_zt0

/* RDSVL needs only SMEN, not streaming mode. */
fn aarch64_sme_svl
    rdsvl   x0, #1
    ret
.size aarch64_sme_svl, . - aarch64_sme_svl

fn aarch64_sme_svcr_read
    mrs     x0, svcr
    ret
.size aarch64_sme_svcr_read, . - aarch64_sme_svcr_read

/* Entering or leaving streaming mode, or turning ZA on or off, zeroes what
 * it enters or leaves; the ISB is not needed, SVCR writes being self-
 * synchronising for the instructions after them. */
fn aarch64_sme_svcr_write
    msr     svcr, x0
    ret
.size aarch64_sme_svcr_write, . - aarch64_sme_svcr_write

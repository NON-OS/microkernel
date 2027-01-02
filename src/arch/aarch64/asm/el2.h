/* Drop to EL1 if firmware, or PSCI for a secondary or a core coming back
 * from a powerdown idle state, entered at EL2. Every
 * EL2 control is per CPU and resets UNKNOWN, and EL2 has no vectors here,
 * so anything left trapping hangs the CPU the first time EL1 touches it.
 * Bits from the Arm ARM (DDI 0487), each gated on the ID register that
 * says the feature exists; a bit for an absent feature is RES0 or RES1 and
 * is written as such. Leaves x0 alone, for the secondary context id.
 *
 * Some CPUs run EL2 with HCR_EL2.E2H stuck at 1: those that say so with
 * ID_AA64MMFR4_EL1.E2H0 negative, and the M series of Apple, which predate that
 * field and say nothing. E2H changes the layout of CNTHCTL_EL2 and
 * CPTR_EL2, and turns an EL2 write of an _EL1 register into a write of
 * its EL2 twin, so the steps that depend on it read E2H back from
 * HCR_EL2 and take the layout the CPU actually has.
 *   HCR_EL2       RW: EL1 is AArch64. APK and API with pointer
 *                 authentication, or EL1 key writes and PAC
 *                 instructions trap. ATA with MTE2, or GCR_EL1 does.
 *                 E2H where E2H0 says it cannot be 0; TGE stays 0.
 *   VPIDR_EL2,    MIDR_EL1 and MPIDR_EL1 of this CPU, which EL1 then reads
 *   VMPIDR_EL2    through them: their fields reset UNKNOWN (Arm system
 *                 register descriptions, 2026-03), firmware has set them on
 *                 the boot CPU only, and the roster finds a CPU by MPIDR_EL1.
 *                 EL2 reads the true pair, so a boot CPU, a secondary and a
 *                 CPU back from powerdown each write their own
 *   VTTBR_EL2     VMID 0. With stage 2 off it still tags what EL1 puts in
 *                 the TLB, and a broadcast TLBI reaches its own VMID alone,
 *                 so every CPU has to hold the same one (Arm ARM, DDI 0487)
 *   CNTHCTL_EL2   EL1PCEN and EL1PCTEN, EL1 reaches the physical counter
 *                 and timer: bits 1:0, or bits 11:10 with E2H. Written
 *                 whole: among the rest, which reset UNKNOWN, are traps of
 *                 the virtual timer and masks of both timers
 *   CNTVOFF_EL2   virtual counter equals physical
 *   CPTR_EL2      without E2H, RES1 bits only, 0x33ff, less TZ with SVE
 *                 and TSM with SME, which are RES1 only without them.
 *                 With E2H it takes the layout of CPACR_EL1, where 0 traps:
 *                 FPEN, and ZEN with SVE and SMEN with SME, all 0b11
 *   ZCR_EL2       LEN at its largest, so the vector length of EL1 is uncapped
 *   SMCR_EL2      with SME, LEN at its largest, so EL1 streaming vector
 *                 length is uncapped, and EZT0 with SME2, or a ZT0 move
 *                 at EL1 or EL0 traps here
 *   HSTR_EL2      no trapped system registers
 *   HFG*TR_EL2    with fine-grained traps, none set: a 0, but with SME bits
 *                 54 and 55, nSMPRI_EL1 and nTPIDR2_EL0, where the 0 is
 *                 the trap and a thread switch moves TPIDR2_EL0
 *   HCRX_EL2      with it present, every extra control off
 *   MDCR_EL2      no debug, PMU or trace traps; HPMN = PMCR_EL0.N so EL1
 *                 sees every event counter, and with SPE or TRBE their
 *                 buffers owned by EL1 (E2PB, E2TB = 0b11), not trapped
 *   ICC_SRE_EL2   on a GICv3, SRE plus Enable, or EL1 cannot turn on its
 *                 own system-register interface
 *   VM_TMR_FIQ_ENA_EL2  on Apple cores only (MIDR_EL1 implementer
 *                 0x61), an IMP-DEF register, s3_5_c15_c1_3 in m1n1
 *                 cpu_regs.h: ENA_V and ENA_P, bits 0 and 1, let EL1
 *                 virtual and physical timers raise their FIQs. Linux,
 *                 running at EL2, clears and sets them to mask and unmask
 *                 its guests' timers (irq-apple-aic.c); the tick of EL1 is one
 *                 of those timers here, and with ENA_P clear it never
 *                 comes. Any other core leaves the encoding alone.
 *   SCTLR_EL1     MMU and caches off, RES1 bits 11/20/22/23/28/29;
 *                 written as SCTLR_EL12 with E2H, since sctlr_el1 would
 *                 name SCTLR_EL2 */
.macro drop_from_el2
    mrs     x9, CurrentEL
    cmp     x9, #(2 << 2)
    b.ne    9f

    mov     x9, #(1 << 31)
    mrs     x10, id_aa64isar1_el1
    tst     x10, #0xff0                 /* APA, API */
    b.ne    1f
    mrs     x10, S3_0_C0_C6_2           /* ID_AA64ISAR2_EL1 */
    tst     x10, #0xf000                /* APA3 */
    b.eq    2f
1:  orr     x9, x9, #(3 << 40)          /* APK | API */
2:  mrs     x10, id_aa64pfr1_el1
    ubfx    x10, x10, #8, #4            /* MTE */
    cmp     x10, #2
    b.lo    3f
    orr     x9, x9, #(1 << 56)          /* ATA */
3:  mrs     x10, S3_0_C0_C7_4           /* ID_AA64MMFR4_EL1 */
    sbfx    x10, x10, #24, #4           /* E2H0, signed */
    tbz     x10, #63, 15f
    orr     x9, x9, #(1 << 34)          /* E2H, which such a CPU holds at 1 */
15: msr     hcr_el2, x9
    isb
    mrs     x9, midr_el1
    msr     vpidr_el2, x9
    mrs     x9, mpidr_el1
    msr     vmpidr_el2, x9
    msr     vttbr_el2, xzr

    /* From here E2H is read back rather than assumed: a CPU that predates
     * the E2H0 field can hold it at 1 and report nothing. */
    mrs     x10, hcr_el2
    tbnz    x10, #34, 16f
    mov     x9, #3                      /* EL1PCEN, EL1PCTEN */
    b       17f
16: mov     x9, #(3 << 10)              /* the same two, where E2H moves them */
17: msr     cnthctl_el2, x9
    msr     cntvoff_el2, xzr
    msr     hstr_el2, xzr

    mrs     x10, id_aa64pfr0_el1
    ubfx    x11, x10, #32, #4           /* SVE */
    mrs     x12, id_aa64pfr1_el1
    ubfx    x12, x12, #24, #4           /* SME */
    mrs     x9, hcr_el2
    tbnz    x9, #34, 18f
    mov     x9, #0x33ff
    cbz     x11, 4f
    bic     x9, x9, #(1 << 8)           /* TZ */
4:  cbz     x12, 5f
    bic     x9, x9, #(1 << 12)          /* TSM */
    b       5f
18: mov     x9, #(3 << 20)              /* FPEN */
    cbz     x11, 19f
    orr     x9, x9, #(3 << 16)          /* ZEN */
19: cbz     x12, 5f
    orr     x9, x9, #(3 << 24)          /* SMEN */
5:  msr     cptr_el2, x9
    isb
    cbz     x11, 6f
    mov     x9, #0xf
    msr     S3_4_C1_C2_0, x9            /* ZCR_EL2 */

6:  cbz     x12, 62f
    mov     x9, #0xf                    /* LEN at its largest */
    mrs     x11, S3_0_C0_C4_5           /* ID_AA64SMFR0_EL1 */
    ubfx    x11, x11, #56, #4           /* SMEver: SME2 and on */
    cbz     x11, 61f
    orr     x9, x9, #(1 << 30)          /* EZT0 */
61: msr     S3_4_C1_C2_6, x9            /* SMCR_EL2 */
    isb

62: mrs     x9, id_aa64mmfr0_el1
    ubfx    x9, x9, #56, #4             /* FGT */
    cbz     x9, 7f
    mov     x9, xzr
    cbz     x12, 63f
    mov     x9, #(3 << 54)              /* nTPIDR2_EL0, nSMPRI_EL1 */
63: msr     S3_4_C1_C1_4, x9            /* HFGRTR_EL2 */
    msr     S3_4_C1_C1_5, x9            /* HFGWTR_EL2 */
    msr     S3_4_C1_C1_6, xzr           /* HFGITR_EL2 */
    msr     S3_4_C3_C1_4, xzr           /* HDFGRTR_EL2 */
    msr     S3_4_C3_C1_5, xzr           /* HDFGWTR_EL2 */
7:  mrs     x9, id_aa64mmfr1_el1
    ubfx    x9, x9, #40, #4             /* HCX */
    cbz     x9, 8f
    msr     S3_4_C1_C2_2, xzr           /* HCRX_EL2 */

8:  mrs     x9, id_aa64dfr0_el1
    mov     x12, xzr
    ubfx    x11, x9, #8, #4             /* PMUVer */
    cbz     x11, 12f
    cmp     x11, #0xf                   /* an IMPLEMENTATION DEFINED PMU */
    b.eq    12f
    mrs     x12, pmcr_el0
    ubfx    x12, x12, #11, #5           /* N, as HPMN: every counter EL1 */
12: ubfx    x11, x9, #32, #4            /* PMSVer */
    cbz     x11, 13f
    orr     x12, x12, #(3 << 12)        /* E2PB: EL1 owns SPE buffer */
13: ubfx    x11, x9, #44, #4            /* TraceBuffer */
    cbz     x11, 14f
    orr     x12, x12, #(3 << 24)        /* E2TB: EL1 owns the trace buffer */
14: msr     mdcr_el2, x12

    ubfx    x9, x10, #24, #4            /* GIC system registers */
    cbz     x9, 10f
    mrs     x9, S3_4_C12_C9_5           /* ICC_SRE_EL2 */
    mov     x11, #0x9                   /* SRE | Enable */
    orr     x9, x9, x11
    msr     S3_4_C12_C9_5, x9
    isb

10: mrs     x9, midr_el1
    ubfx    x9, x9, #24, #8             /* Implementer */
    cmp     x9, #0x61                   /* Apple */
    b.ne    22f
    mrs     x9, S3_5_C15_C1_3           /* VM_TMR_FIQ_ENA_EL2 */
    orr     x9, x9, #3                  /* ENA_V | ENA_P */
    msr     S3_5_C15_C1_3, x9
22: mov     x9, #0x0838
    movk    x9, #0x30C5, lsl #16
    mrs     x10, hcr_el2
    tbnz    x10, #34, 20f
    msr     sctlr_el1, x9
    b       21f
20: msr     S3_5_C1_C0_0, x9            /* SCTLR_EL12 */
21:
    mov     x9, #0x3C5                  /* EL1h, DAIF masked */
    msr     spsr_el2, x9
    adr     x9, 9f
    msr     elr_el2, x9
    eret
9:
.endm

/* What a secondary says of its start, in its record of AARCH64_START
 * (boot/multicore/start_record.rs), for the boot CPU to read when the CPU
 * does not check in. The record is one line, no other CPU writes it while
 * this one starts, and each word goes out to memory at once: this CPU may
 * have its MMU off, and the boot CPU reads through its caches. Nothing
 * here is an atomic, which a CPU refuses before its MMU is on. */

/* The steps and offsets start_record.rs holds too; a proof compares them. */
#define START_RECORDS     256
#define START_RECORD_SIZE 128
#define START_STACK       8
#define START_INDEX       16
#define START_STEP        24
#define START_LEVEL       32
#define START_ESR         40
#define START_FAR         56
#define START_ENTERED     1
#define START_STACKED     2
#define START_DROPPED     3
#define START_MMU_ON      4

/* x13 holds the record of this CPU from its entry to its first Rust line. */
.macro START_SAY step
    mov     x9, #\step
    str     x9, [x13, #START_STEP]
    dc      civac, x13
    dsb     sy
.endm

/* The record of this CPU into x13 by its MPIDR_EL1, zero when it has none;
 * x1 the affinity, in the shape the device tree gives cpu/reg. Only at EL2,
 * or where EL1 is sure to read its own. Uses x1-x3. */
.macro START_FIND_RECORD
    mrs     x1, mpidr_el1
    and     x2, x1, #0xffffff           /* Aff2, Aff1, Aff0 */
    ubfx    x1, x1, #32, #8             /* Aff3 */
    orr     x1, x2, x1, lsl #32
    adrp    x13, AARCH64_START
    add     x13, x13, :lo12:AARCH64_START
    mov     x2, #START_RECORDS
71: ldr     x3, [x13, #START_STACK]
    cbz     x3, 72f                     /* no CPU was given this record */
    ldr     x3, [x13]
    cmp     x3, x1
    b.eq    73f
72: add     x13, x13, #START_RECORD_SIZE
    subs    x2, x2, #1
    b.ne    71b
    mov     x13, xzr
73:
.endm

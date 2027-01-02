/* Entry for a CPU firmware parked on a spin table.
 *
 * Such a CPU polls its cpu-release-addr and branches to the address the
 * kernel writes there, with no argument (Devicetree Specification v0.4,
 * 5.4.2: the spin-table enable method). PSCI's CPU_ON carries the record of
 * the CPU in x0; here the CPU looks its record up by its own MPIDR affinity
 * in AARCH64_START (boot/multicore/start_record.rs), which the boot CPU
 * wrote to the point of coherency before the release: this CPU runs with
 * its MMU and data cache off and reads memory, not anyone's cache.
 *
 * A CPU with no record was released by mistake. It leaves the affinity it
 * read, with bit 63 set, in AARCH64_START_STRAY and waits for ever, which is
 * better than running on a stack another CPU owns. */

#include "start_step.h"

.section .text._aarch64_spin_table_start, "ax", %progbits
.balign 16
.globl _aarch64_spin_table_start
.type  _aarch64_spin_table_start, %function

_aarch64_spin_table_start:
    START_FIND_RECORD
    mov     x0, x13
    cbz     x0, 1f
    b       _aarch64_secondary_start    /* b reaches further than cbnz */
1:  orr     x1, x1, #(1 << 63)
    adrp    x2, AARCH64_START_STRAY
    add     x2, x2, :lo12:AARCH64_START_STRAY
    str     x1, [x2]
    dc      civac, x2
    dsb     sy
2:  wfe
    b       2b

.size _aarch64_spin_table_start, . - _aarch64_spin_table_start

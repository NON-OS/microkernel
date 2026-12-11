/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

/* Clear the CPU's MDS buffers on the way back to user mode.
 *
 * Placed on the to-user branch of every iretq stub, after swapgs and the
 * last general register restore, directly before iretq, so nothing the
 * kernel reads or writes after it reaches the buffers. NONOS_MD_CLEAR is
 * set at boot from CPUID's MD_CLEAR bit; a part without it skips the VERW.
 * The cmp and VERW clobber flags, and iretq reloads RFLAGS from the frame.
 * The syscall return clears through kernel_exit instead. The same
 * instructions as `verw_to_user!` in spectre_mitigations/mds.rs.
 */
.macro VERW_TO_USER
    cmp     byte ptr [rip + NONOS_MD_CLEAR], 0
    je      37f
    verw    word ptr [rip + NONOS_VERW_SEL]
37:
.endm

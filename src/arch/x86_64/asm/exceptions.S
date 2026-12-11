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

/* Exception and interrupt trampolines, one explicit entry per vector.
 *
 * These were macro-generated Rust naked functions; they are now written
 * once each, here, so the exact instructions guarding every kernel entry
 * from user context are a single file a reviewer reads top to bottom.
 * The two bodies live in assembler macros directly below, and every
 * vector is an explicit one-line instantiation naming the C shim it
 * calls, so nothing about the binding is generated or implicit.
 *
 * The contract, identical to the Rust originals:
 *  - swapgs runs on entry and exit exactly when the interrupted CPL was
 *    user, decided from the CS low bits of the frame. The frame sits at
 *    rsp + 8 for vectors without an error code and rsp + 16 with one.
 *  - all general registers are saved, rbp anchors the saved area, and
 *    the shim receives a pointer to the hardware frame in rdi (and the
 *    error code in rsi for the vectors that push one).
 *  - fxsave runs over a 16-aligned 512-byte area so the handler may use
 *    SSE without corrupting the interrupted context; fxrstor restores.
 *  - the err variant drops the error code before iretq.
 *
 * Shims are #[no_mangle] extern "C" functions on the Rust side; each
 * reads the frame and forwards to its handler. The IDT installs the
 * trampoline symbols defined here.
 */

.intel_syntax noprefix
.text

/* Body for vectors that push no error code: frame CS at rsp + 8. */
#include "clear_ac.inc"
#include "verw.inc"
#include "tramp_noerr.inc"
#include "tramp_err.inc"
#include "tramp_ctx.inc"

/* faults and traps without an error code */
TRAMP_NOERR de_trampoline        nonos_trap_de
TRAMP_NOERR db_trampoline        nonos_trap_db
TRAMP_NOERR bp_trampoline        nonos_trap_bp
TRAMP_NOERR of_trampoline        nonos_trap_of
TRAMP_NOERR br_trampoline        nonos_trap_br
TRAMP_NOERR ud_trampoline        nonos_trap_ud
TRAMP_NOERR nm_trampoline        nonos_trap_nm
TRAMP_NOERR mf_trampoline        nonos_trap_mf
TRAMP_NOERR xf_trampoline        nonos_trap_xf
TRAMP_NOERR ve_trampoline        nonos_trap_ve

/* faults that push an error code */
TRAMP_ERR   ts_trampoline        nonos_trap_ts
TRAMP_ERR   np_trampoline        nonos_trap_np
TRAMP_ERR   ss_trampoline        nonos_trap_ss
TRAMP_ERR   gpf_trampoline       nonos_trap_gpf
TRAMP_ERR   ac_trampoline        nonos_trap_ac
TRAMP_ERR   page_fault_trampoline nonos_trap_pf

/* interrupts */
TRAMP_NOERR keyboard_trampoline  nonos_trap_keyboard
TRAMP_NOERR mouse_trampoline     nonos_trap_mouse
TRAMP_NOERR int80_trampoline     nonos_trap_int80
TRAMP_CTX   timer_trampoline     timer_trap_handler

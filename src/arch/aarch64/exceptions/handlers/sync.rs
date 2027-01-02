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

//! Synchronous exception entries. From EL0, SVC, FP/SIMD and SME traps are
//! handled here. From EL1, an access to a page that is mapped by now runs
//! again. Anything else goes to the trap contract.

use crate::arch::aarch64::exceptions::early_walk;
use crate::arch::aarch64::exceptions::frame::ExceptionFrame;
use crate::arch::aarch64::fpu::{try_enable_for_current_task, try_sme_for_current_task};
use crate::arch::trap::contract::deliver;
use crate::process::accounting;
use crate::process::signal::SIGILL;
use crate::sys::serial::Line;

use super::svc;

/// # Safety
/// Called only by the EL1 vector entry, with `frame` the frame it just saved
/// on the stack of this CPU, live and unaliased until this returns.
#[no_mangle]
pub(crate) unsafe extern "C" fn aarch64_exc_sync_current(frame: *mut ExceptionFrame) {
    // SAFETY: the frame of the vector entry, live and unaliased (this fn contract).
    let frame = unsafe { &*frame };
    if early_walk::is_over(frame) {
        return;
    }
    deliver(frame)
}

const EC_FP_ACCESS: u8 = 0x07;
const EC_SVC64: u8 = 0x15;
/// Instruction and data aborts from EL0 (Arm ARM, ESR_EL1.EC).
const EC_ABORT_LOWER: [u8; 2] = [0x20, 0x24];
const EC_SME: u8 = 0x1D;
/// ESR.ISS.SMTC for an SME instruction trapped because SME is shut. The
/// other values (streaming mode or ZA off when needed) are the task
/// fault; every refusal ends the task with SIGILL and says why.
const SMTC_SHUT: u64 = 0;

/// # Safety
/// Called only by the EL1 vector entry, with `frame` the frame it just saved
/// on the stack of this CPU, live and unaliased until this returns.
#[no_mangle]
pub(crate) unsafe extern "C" fn aarch64_exc_sync_lower(frame: *mut ExceptionFrame) {
    // SAFETY: the frame of the vector entry, live and unaliased (this fn contract).
    let frame = unsafe { &mut *frame };
    serve_lower(frame);
    // A thread whose group is being ended returns to no user instruction.
    crate::process::exit::park_if_ending();
}

fn serve_lower(frame: &mut ExceptionFrame) {
    let ec = ((frame.esr >> 26) & 0x3F) as u8;
    if ec == EC_SVC64 {
        svc::dispatch(frame);
        return;
    }
    if ec == EC_FP_ACCESS {
        if try_enable_for_current_task() {
            return;
        }
        refuse_fp(frame)
    }
    if ec == EC_SME {
        if frame.esr & 0x7 == SMTC_SHUT && try_sme_for_current_task() {
            return;
        }
        refuse_sme(frame)
    }
    if EC_ABORT_LOWER.contains(&ec) {
        let pid = crate::process::current_pid().unwrap_or(0);
        accounting::bump(pid, accounting::Kind::Fault);
        accounting::bump_total(accounting::Total::Faults);
    }
    deliver(frame)
}

/// An EL0 task touched the vector registers and there is nowhere to keep its
/// FP/SIMD state. Enabling the unit for it would hand it the registers of
/// whichever task last used them, so the task is ended with SIGILL and the
/// CPU goes on to the next one.
///
/// The exit path needs no FP/SIMD: the kernel is built without it, so FPEN
/// stays as the trap left it, and the next task `prepare_incoming` sets it
/// before that task runs.
/// An EL0 SME instruction the kernel will not run: SME is not offered to
/// tasks (SMTC 0), or the instruction needed streaming mode or ZA the task
/// had not turned on (SMTC 1 to 4). Either way the task, and SIGILL.
fn refuse_sme(frame: &ExceptionFrame) -> ! {
    let why: &[u8] = if frame.esr & 0x7 == SMTC_SHUT { b"not offered" } else { b"mode not on" };
    Line::new()
        .str(b"[SME] refused: EL0 SME instruction, ")
        .str(why)
        .str(b", pid=")
        .dec(u64::from(crate::process::current_pid().unwrap_or(0)))
        .str(b" elr=")
        .hex(frame.elr)
        .str(b" signal=SIGILL")
        .end();
    crate::process::terminate_process_on_fault(SIGILL)
}

fn refuse_fp(frame: &ExceptionFrame) -> ! {
    Line::new()
        .str(b"[FPU] refused: EL0 FP/SIMD access with no per-task FP slot, pid=")
        .dec(u64::from(crate::process::current_pid().unwrap_or(0)))
        .str(b" elr=")
        .hex(frame.elr)
        .str(b" signal=SIGILL")
        .end();
    crate::process::terminate_process_on_fault(SIGILL)
}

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

//! The #UD invalid opcode handler: dumps the trap and halts at once for a
//! kernel fault; for a user fault logs, never reading user RIP bytes, and
//! ends the process group.

use x86_64::structures::idt::InterruptStackFrame;

use super::context::{log_exception, ExceptionContext};
use super::rip_probe::rip_byte_range_mapped;
use crate::arch::x86_64::diag::emit_fatal_notice;
use crate::interrupts::stats;

pub fn handle(frame: InterruptStackFrame) {
    crate::arch::x86_64::diag::dump_trap(b"UD", &frame, None, None);
    let ctx = ExceptionContext::from_frame(&frame);
    if !ctx.is_user_mode() {
        emit_fatal_notice(b"UD", ctx.instruction_pointer);
        // Straight to the panic path: nothing between the fatal line and it
        // allocates or takes a lock, since the fault may have come while this
        // CPU held one (those of the heap, those of the serial port).
        crate::boot::panic::fatal();
    }
    log_exception("INVALID OPCODE", &ctx);
    stats::increment_exceptions();

    log_instruction_bytes(&ctx);

    terminate_user_process(&ctx);
}

fn log_instruction_bytes(ctx: &ExceptionContext) {
    // The RIP of a user fault is attacker-controlled, so never dereference it here;
    // even a kernel RIP can be unmapped, so prove the range first.
    if ctx.is_user_mode() {
        crate::log::logger::log_error!("Instruction bytes: <user RIP>");
        return;
    }
    let rip = ctx.instruction_pointer;
    if !rip_byte_range_mapped(rip, 16) {
        crate::log::logger::log_error!("Instruction bytes: <RIP unmapped>");
        return;
    }
    let ptr = rip as *const u8;
    // SAFETY: rip_byte_range_mapped proved [rip, rip + 16) mapped and
    // readable kernel memory above; byte reads need no alignment.
    let bytes: [u8; 16] = unsafe {
        let mut buf = [0u8; 16];
        for i in 0..16 {
            buf[i] = *ptr.add(i);
        }
        buf
    };

    crate::log::logger::log_error!(
        "Instruction bytes: {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7]
    );
}

fn terminate_user_process(_ctx: &ExceptionContext) -> ! {
    crate::log::logger::log_error!("Terminating user process: invalid instruction");
    crate::process::exit::end_group_on_exception(crate::process::signal::SIGILL, -4)
}

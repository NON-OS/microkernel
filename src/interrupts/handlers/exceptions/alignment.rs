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

//! The #AC alignment check handler: logs and counts the fault, ends a user
//! process group with SIGBUS, and halts fatally on a kernel fault.

use x86_64::structures::idt::InterruptStackFrame;

use super::context::{log_exception, ExceptionContext};
use crate::arch::x86_64::diag::emit_fatal_notice;
use crate::interrupts::stats;
use crate::security::observability::redact::redact_address;

pub fn handle(frame: InterruptStackFrame) {
    let ctx = ExceptionContext::from_frame(&frame);
    if !ctx.is_user_mode() {
        emit_fatal_notice(b"AC", ctx.instruction_pointer);
    }
    log_exception("ALIGNMENT CHECK", &ctx);
    stats::increment_exceptions();

    if ctx.is_user_mode() {
        handle_user_alignment(&ctx);
    } else {
        handle_kernel_alignment(&ctx);
    }
}

fn handle_user_alignment(_ctx: &ExceptionContext) -> ! {
    crate::log::logger::log_warning!(
        "User process alignment check at {}",
        redact_address(_ctx.instruction_pointer)
    );
    crate::process::exit::end_group_on_exception(crate::process::signal::SIGBUS, -7)
}

fn handle_kernel_alignment(_ctx: &ExceptionContext) -> ! {
    crate::log::logger::log_error!(
        "Kernel alignment check at {}",
        redact_address(_ctx.instruction_pointer)
    );
    crate::boot::panic::fatal();
}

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

//! The #VE virtualization exception handler: reads `VeInfo` when a VE info
//! page is configured (none is), ends a user group with SIGBUS, and halts
//! on a kernel fault after logging the exit reason.

use x86_64::structures::idt::InterruptStackFrame;

use super::context::{log_exception, ExceptionContext};
use crate::arch::x86_64::diag::emit_fatal_notice;
use crate::interrupts::stats;
use crate::security::observability::redact::redact_address;

const VE_INFO_ADDRESS: u64 = 0;

pub fn handle(frame: InterruptStackFrame) {
    let ctx = ExceptionContext::from_frame(&frame);
    if !ctx.is_user_mode() {
        emit_fatal_notice(b"VE", ctx.instruction_pointer);
    }
    log_exception("VIRTUALIZATION EXCEPTION", &ctx);
    stats::increment_exceptions();

    let ve_info = read_ve_info();
    log_ve_details(&ve_info);

    if ctx.is_user_mode() {
        handle_user_mode_ve(&ctx);
    } else {
        handle_kernel_mode_ve(&ctx, &ve_info);
    }
}

#[derive(Debug, Clone, Copy)]
struct VeInfo {
    exit_reason: u32,
    exit_qualification: u64,
    guest_linear_address: u64,
    guest_physical_address: u64,
}

fn read_ve_info() -> VeInfo {
    if VE_INFO_ADDRESS == 0 {
        return VeInfo {
            exit_reason: 0,
            exit_qualification: 0,
            guest_linear_address: 0,
            guest_physical_address: 0,
        };
    }

    // SAFETY: Reading from VE info page if configured
    unsafe {
        let info_ptr = VE_INFO_ADDRESS as *const u64;
        VeInfo {
            exit_reason: (info_ptr.read_volatile() & 0xFFFF_FFFF) as u32,
            exit_qualification: info_ptr.add(1).read_volatile(),
            guest_linear_address: info_ptr.add(2).read_volatile(),
            guest_physical_address: info_ptr.add(3).read_volatile(),
        }
    }
}

fn log_ve_details(info: &VeInfo) {
    let reason_name = match info.exit_reason {
        0 => "Exception/NMI",
        1 => "External Interrupt",
        48 => "EPT Violation",
        49 => "EPT Misconfiguration",
        56 => "APIC Access",
        _ => "Unknown",
    };

    crate::log::logger::log_error!(
        "VE: reason={} ({}) qual={:#x} gla={} gpa={}",
        info.exit_reason,
        reason_name,
        info.exit_qualification,
        redact_address(info.guest_linear_address),
        redact_address(info.guest_physical_address)
    );
}

fn handle_user_mode_ve(ctx: &ExceptionContext) -> ! {
    crate::log::logger::log_error!(
        "User process triggered virtualization exception at {}",
        redact_address(ctx.instruction_pointer)
    );

    crate::process::exit::end_group_on_exception(crate::process::signal::SIGBUS, -7)
}

fn handle_kernel_mode_ve(ctx: &ExceptionContext, info: &VeInfo) {
    crate::log::logger::log_critical(&alloc::format!(
        "KERNEL PANIC: Virtualization exception at {}",
        redact_address(ctx.instruction_pointer)
    ));

    crate::log::logger::log_critical(&alloc::format!(
        "VE reason={} qual={:#x} gpa={}",
        info.exit_reason,
        info.exit_qualification,
        redact_address(info.guest_physical_address)
    ));

    crate::boot::panic::fatal();
}

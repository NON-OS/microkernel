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

//! The x86_64 trap contract backend: `report_fatal` prints the label, RIP,
//! RSP, origin and cause detail; `halt_forever` runs `cli` and a `hlt` loop.

use core::arch::asm;

use super::cause::{FaultAccess, PageFaultInfo, TrapCause};
use super::frame::TrapFrame;
use crate::sys::serial::Line;

pub(super) fn report_fatal<F: TrapFrame>(frame: &F, cause: &TrapCause) {
    // Each line whole, through the fatal writer: the trap may have come while
    // the lock of the port was held.
    let mut l = Line::new();
    l.str(b"!!! KERNEL FATAL TRAP: ").str(label_for(cause).as_bytes()).str(b" !!!").end_fatal();
    let mut l = Line::new();
    l.str(b"  RIP=").hex(frame.instruction_pointer()).str(b"  RSP=").hex(frame.stack_pointer());
    l.str(b"  origin=").str(if frame.from_user() { b"user" } else { b"kernel" }).end_fatal();
    report_cause_detail(cause);
}

pub(super) fn halt_forever() -> ! {
    // Classification has already produced a fatal verdict, so resuming is
    // not an option. cli stops any further interrupt arrival on this CPU;
    // the hlt loop covers spurious wake-ups (an NMI can break a single hlt)
    // by re-halting immediately.
    crate::arch::x86_64::interrupt::cli();
    loop {
        // SAFETY: hlt touches no memory and only waits for an interrupt.
        unsafe {
            asm!("hlt", options(nomem, nostack));
        }
    }
}

fn label_for(cause: &TrapCause) -> &'static str {
    match cause {
        TrapCause::PageFault(_) => "Page Fault (#PF)",
        TrapCause::ProtectionFault { .. } => "General Protection (#GP)",
        TrapCause::StackSegment { .. } => "Stack Segment (#SS)",
        TrapCause::SegmentNotPresent { .. } => "Segment Not Present (#NP)",
        TrapCause::InvalidTss { .. } => "Invalid TSS (#TS)",
        TrapCause::InvalidOpcode => "Invalid Opcode (#UD)",
        TrapCause::Alignment => "Alignment Check (#AC)",
        TrapCause::DivideError => "Divide Error (#DE)",
        TrapCause::Overflow => "Overflow (#OF)",
        TrapCause::BoundRange => "Bound Range (#BR)",
        TrapCause::DeviceNotAvailable => "Device Not Available (#NM)",
        TrapCause::X87FloatingPoint => "x87 FP (#MF)",
        TrapCause::SimdFloatingPoint => "SIMD FP (#XM)",
        TrapCause::Virtualization => "Virtualization (#VE)",
        TrapCause::ControlProtection { .. } => "Control Protection (#CP)",
        TrapCause::DoubleFault { .. } => "Double Fault (#DF)",
        TrapCause::MachineCheck => "Machine Check (#MC)",
        TrapCause::Nmi => "Non-Maskable Interrupt",
        TrapCause::OtherException(_) => "Unhandled Exception",
    }
}

fn report_cause_detail(cause: &TrapCause) {
    match cause {
        TrapCause::PageFault(info) => report_page_fault(info),
        TrapCause::ProtectionFault { error_code }
        | TrapCause::StackSegment { error_code }
        | TrapCause::SegmentNotPresent { error_code }
        | TrapCause::InvalidTss { error_code }
        | TrapCause::ControlProtection { error_code }
        | TrapCause::DoubleFault { error_code } => {
            Line::new().str(b"  err=").hex(*error_code).end_fatal();
        }
        TrapCause::OtherException(vec) => {
            Line::new().str(b"  vec=").hex(*vec as u64).end_fatal();
        }
        _ => {}
    }
}

fn report_page_fault(info: &PageFaultInfo) {
    let mut l = Line::new();
    l.str(b"  CR2=").hex(info.fault_address).str(access_label(info.access).as_bytes());
    l.str(if info.present { b" present" } else { b" not-present" });
    l.str(if info.user { b" user" } else { b" supervisor" }).end_fatal();
}

fn access_label(access: FaultAccess) -> &'static str {
    match access {
        FaultAccess::Read => " read",
        FaultAccess::Write => " write",
        FaultAccess::InstructionFetch => " ifetch",
    }
}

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

//! Where a trap goes on aarch64 and riscv64, whose synchronous handlers
//! hand it to `deliver` of src/arch/trap/contract, run here as it ships
//! with its policy and signal choice. A fault a program takes in user mode,
//! on a good stack or a bad one, ends that program with the signal its kind
//! maps to, and no other; only a double fault, a machine check or an NMI
//! stops the machine from there. A fault in the kernel stops the machine.
//! Here the stop and the end of a program record what they were asked for
//! and unwind, in place of halting and tearing down.

use std::panic::{catch_unwind, panic_any, AssertUnwindSafe};

/// What a delivery came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ended {
    /// The program that trapped ended with this signal.
    Program(u8),
    /// The machine stopped.
    Halted,
}

#[path = "../../../../src/arch/trap/contract"]
mod contract {
    mod cause;
    mod class;
    mod delivery;
    mod frame;
    mod policy;
    mod signal;

    pub use cause::{FaultAccess, PageFaultInfo, TrapCause};
    pub use delivery::deliver;
    pub use frame::TrapFrame;

    /// The development line of a user fault says nothing here; its words
    /// are held apart (end_said_tests.rs).
    mod fault_said {
        use super::cause::TrapCause;
        use super::class::FaultKind;
        use super::frame::TrapFrame;

        pub(super) fn say<F: TrapFrame>(_: &F, _: FaultKind, _: &TrapCause, _: u8) {}
    }

    mod fatal {
        use super::cause::TrapCause;
        use super::frame::TrapFrame;

        pub(super) fn enter<F: TrapFrame>(_frame: &F, _cause: &TrapCause) -> ! {
            std::panic::panic_any(super::super::Ended::Halted)
        }
    }
}

use crate::process::signal::{SIGBUS, SIGFPE, SIGILL, SIGSEGV};
use contract::{deliver, FaultAccess, PageFaultInfo, TrapCause, TrapFrame};

/// The program's own end, as `terminate_process_on_fault` is asked for it.
pub(crate) fn program_ends(signo: u8) -> ! {
    panic_any(Ended::Program(signo))
}

struct Frame {
    user: bool,
    rsp: u64,
    cause: TrapCause,
}

impl TrapFrame for Frame {
    fn instruction_pointer(&self) -> u64 {
        0x40_1000
    }
    fn stack_pointer(&self) -> u64 {
        self.rsp
    }
    fn from_user(&self) -> bool {
        self.user
    }
    fn cause(&self) -> TrapCause {
        self.cause
    }
}

fn delivered(user: bool, rsp: u64, cause: TrapCause) -> Ended {
    let frame = Frame { user, rsp, cause };
    let out =
        catch_unwind(AssertUnwindSafe(|| deliver(&frame))).expect_err("deliver returns never");
    *out.downcast::<Ended>().expect("an end the contract asks for")
}

fn page(fault_address: u64, access: FaultAccess, present: bool) -> TrapCause {
    TrapCause::PageFault(PageFaultInfo { fault_address, access, present, user: true })
}

/// Every cause, with the signal a program that takes it in user mode ends
/// with, or None where the machine stops. The match has no catch-all, so a
/// new cause does not build until it is placed here.
fn every_cause() -> Vec<(TrapCause, Option<u8>)> {
    let all = [
        page(0, FaultAccess::Write, false),
        TrapCause::ProtectionFault { error_code: 0 },
        TrapCause::StackSegment { error_code: 0 },
        TrapCause::SegmentNotPresent { error_code: 0x10 },
        TrapCause::InvalidTss { error_code: 0x28 },
        TrapCause::InvalidOpcode,
        TrapCause::Alignment,
        TrapCause::DivideError,
        TrapCause::Overflow,
        TrapCause::BoundRange,
        TrapCause::DeviceNotAvailable,
        TrapCause::X87FloatingPoint,
        TrapCause::SimdFloatingPoint,
        TrapCause::Virtualization,
        TrapCause::ControlProtection { error_code: 3 },
        TrapCause::DoubleFault { error_code: 0 },
        TrapCause::MachineCheck,
        TrapCause::Nmi,
        TrapCause::OtherException(22),
    ];
    all.into_iter()
        .map(|c| {
            let ends = match c {
                TrapCause::PageFault(_)
                | TrapCause::ProtectionFault { .. }
                | TrapCause::StackSegment { .. }
                | TrapCause::SegmentNotPresent { .. }
                | TrapCause::InvalidTss { .. }
                | TrapCause::ControlProtection { .. }
                | TrapCause::DeviceNotAvailable
                | TrapCause::Virtualization
                | TrapCause::OtherException(_) => Some(SIGSEGV),
                TrapCause::InvalidOpcode => Some(SIGILL),
                TrapCause::Alignment => Some(SIGBUS),
                TrapCause::DivideError
                | TrapCause::Overflow
                | TrapCause::BoundRange
                | TrapCause::X87FloatingPoint
                | TrapCause::SimdFloatingPoint => Some(SIGFPE),
                TrapCause::DoubleFault { .. } | TrapCause::MachineCheck | TrapCause::Nmi => None,
            };
            (c, ends)
        })
        .collect()
}

#[test]
fn a_fault_in_user_mode_ends_that_program_with_the_signal_of_its_kind() {
    for (cause, ends) in every_cause() {
        let want = ends.map_or(Ended::Halted, Ended::Program);
        assert_eq!(delivered(true, 0x7FFF_0000_0000, cause), want, "{cause:?}");
    }
}

#[test]
fn a_bad_user_stack_ends_the_program_as_any_other_fault_does() {
    // A push onto a stack the program broke: null, unmapped, in the kernel
    // half, or not canonical. The CPU took the trap on a kernel stack.
    for rsp in [0, 8, 0x7FFF_DEAD_0000, 0xFFFF_8000_0000_0000, 0x8000_0000_0000, u64::MAX] {
        for cause in [
            page(rsp.wrapping_sub(8), FaultAccess::Write, false),
            page(rsp.wrapping_sub(8), FaultAccess::Write, true),
            TrapCause::StackSegment { error_code: 0 },
            TrapCause::ProtectionFault { error_code: 0 },
        ] {
            assert_eq!(
                delivered(true, rsp, cause),
                Ended::Program(SIGSEGV),
                "rsp {rsp:#x} {cause:?}"
            );
        }
    }
}

#[test]
fn a_fault_in_the_kernel_stops_the_machine() {
    for (cause, _) in every_cause() {
        assert_eq!(delivered(false, 0xFFFF_8000_0010_0000, cause), Ended::Halted, "{cause:?}");
    }
}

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

//! SVC64 from EL0: dispatches x8 with x0 to x5 to the system call table, or to
//! a guest supervisor for an unknown number, and puts the result in x0.

use crate::arch::aarch64::exceptions::frame::ExceptionFrame;
use crate::syscall::contract::{dispatch as contract_dispatch, SyscallArgs};
use crate::syscall::count_syscall;
use crate::syscall::numbers::SyscallNumber;
use crate::syscall::types::errnos;

pub(super) fn dispatch(frame: &mut ExceptionFrame) {
    crate::process::exit::park_if_ending();
    let result_word = match SyscallNumber::from_u64(frame.x8) {
        // A guest naming a native number is refused before the cap table,
        // as on x86_64 (process::foreign::seal::native).
        Some(_) if crate::process::foreign::seal::native(frame.x8) => {
            (-(errnos::EPERM as i64)) as u64
        }
        Some(sc) => {
            count_syscall();
            let args =
                SyscallArgs::new([frame.x0, frame.x1, frame.x2, frame.x3, frame.x4, frame.x5]);
            contract_dispatch(sc, args).value as u64
        }
        // A number this kernel does not know: the Linux call of a guest, which its
        // supervisor answers (process::foreign::redirect), or ENOSYS.
        None => {
            let args = [frame.x0, frame.x1, frame.x2, frame.x3, frame.x4, frame.x5];
            match crate::process::foreign::redirect(frame.x8, args, frame) {
                Some(value) => value,
                None => (-(errnos::ENOSYS as i64)) as u64,
            }
        }
    };
    frame.x0 = result_word;
    crate::process::exit::park_if_ending();
}

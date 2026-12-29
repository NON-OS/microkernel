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

use crate::arch::guest::FRAME_WORDS;
use crate::security::hardening::speculation::{kernel_entry, kernel_exit};
use crate::syscall::contract::{dispatch as contract_dispatch, SyscallArgs};
use crate::syscall::numbers::SyscallNumber;
use crate::syscall::types::errnos;

#[no_mangle]
pub(super) extern "C" fn syscall_handler(
    number: u64,
    arg1: u64,
    arg2: u64,
    arg3: u64,
    arg4: u64,
    arg5: u64,
    arg6: u64,
    frame: *const u64,
) -> u64 {
    // A capsule reaching this point last controlled the branch predictors and
    // the return stack.
    kernel_entry();
    crate::process::exit::park_if_ending();
    // A development kernel keeps the call each process is in (process/stuck).
    #[cfg(feature = "nonos-dev-attest")]
    let pid = stamp_entry(number, frame);
    let value = handle(number, [arg1, arg2, arg3, arg4, arg5, arg6], frame);
    #[cfg(feature = "nonos-dev-attest")]
    crate::process::stuck::leave(pid);
    crate::process::exit::park_if_ending();
    // The CPU buffers still hold what this call read for the kernel: cleared
    // here (VERW, where the CPU reports MD_CLEAR), the last step before the
    // entry routine restores the caller registers and leaves by sysret.
    kernel_exit();
    value
}

fn handle(number: u64, args: [u64; 6], frame: *const u64) -> u64 {
    let [arg1, arg2, arg3, arg4, arg5, arg6] = args;
    let Some(sc) = SyscallNumber::from_u64(number) else {
        // A number this kernel does not know.
        /*
         * SAFETY: `frame` is the rsp the entry code took after its last save,
         * so it points at FRAME_WORDS eight-byte words it pushed on this kernel
         * stack; syscall.S refuses to assemble if it saves any other number.
         * They stay live and untouched until this call returns, and nothing
         * downstream of this reference is unsafe.
         */
        let saved = unsafe { &*(frame as *const [u64; FRAME_WORDS]) };
        return match crate::process::foreign::redirect(number, args, saved) {
            Some(value) => value,
            None => (-(errnos::ENOSYS as i64)) as u64,
        };
    };
    crate::process::accounting::bump(
        crate::process::current_pid().unwrap_or(0),
        crate::process::accounting::Kind::Syscall,
    );
    crate::process::accounting::bump_total(crate::process::accounting::Total::Syscalls);
    // A guest naming a native number is refused before the cap table.
    if crate::process::foreign::seal::native(number) {
        return (-(errnos::EPERM as i64)) as u64;
    }
    let result = contract_dispatch(sc, SyscallArgs::new([arg1, arg2, arg3, arg4, arg5, arg6]));
    result.value as u64
}

/// The call `number` of the current process, from the user RIP and RSP the
/// entry saved in `frame`; its pid back for the stamp at its end.
#[cfg(feature = "nonos-dev-attest")]
fn stamp_entry(number: u64, frame: *const u64) -> u32 {
    let pid = crate::process::current_pid().unwrap_or(0);
    // SAFETY: as in `handle`: `frame` is the FRAME_WORDS words syscall.S
    // pushed on this kernel stack, live until this call returns.
    let saved = unsafe { &*(frame as *const [u64; FRAME_WORDS]) };
    let user = crate::arch::guest::capture(saved);
    crate::process::stuck::enter(pid, number, user.rip, user.rsp);
    pid
}

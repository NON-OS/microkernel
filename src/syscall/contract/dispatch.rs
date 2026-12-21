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

//! `dispatch`: the one entry from the arch shims into syscall handling;
//! resolves the capability of the caller, logs and refuses or ends the process on
//! failure, and otherwise invokes the handler.

use crate::syscall::dispatch::handle_syscall_dispatch;
use crate::syscall::numbers::SyscallNumber;
use crate::syscall::types::errnos;
use crate::syscall::SyscallResult;

use super::args::SyscallArgs;
use super::capability::Capability;

/// The single entry into syscall dispatch from a per-arch shim.
///
/// Resolves the capability of the calling thread against `number`, refuses
/// with `EPERM` if the resolution fails, and otherwise invokes the
/// handler. There is no other path that runs `Capability::resolve`; if a
/// future caller needs to dispatch, they go through this function.
pub fn dispatch(number: SyscallNumber, args: SyscallArgs) -> SyscallResult {
    /*
     * The resolved capability is dropped before the call: MkExit and every
     * other call that leaves on a jump never come back to drop it, and the
     * token it counted stayed allocated after its process ended
     * (NKA-2026-079).
     */
    if Capability::resolve(number, &args).is_none() {
        log_deny(number);
        end_if_undeclared(number);
        return SyscallResult::error(errnos::EPERM);
    }
    invoke(number, args)
}

#[cold]
fn log_deny(number: SyscallNumber) {
    let pid = crate::process::current_pid().unwrap_or(0);
    let line = alloc::format!("[CAP-DENY] pid={} syscall={:?}({})", pid, number, number as u64);
    crate::sys::serial::cap_deny(&line);
}

/*
 * A native capsule that calls outside its signed manifest is ended with
 * SIGSYS; any other refusal stays EPERM (`deny::verdict`).
 */
#[cold]
fn end_if_undeclared(number: SyscallNumber) {
    use super::deny::{kill_line, verdict, Verdict};
    let Some(proc) = crate::process::current_process() else { return };
    let envelope = proc.declared_caps.load(core::sync::atomic::Ordering::Acquire);
    if verdict(envelope, number) == Verdict::Kill {
        crate::log::log_error!("{}", kill_line(proc.pid, &proc.name(), number, envelope));
        drop(proc);
        crate::process::terminate_process_on_fault(crate::process::signal::SIGSYS);
    }
}

#[inline]
fn invoke(number: SyscallNumber, args: SyscallArgs) -> SyscallResult {
    let [a0, a1, a2, a3, a4, a5] = args.raw();
    handle_syscall_dispatch(number, a0, a1, a2, a3, a4, a5)
}

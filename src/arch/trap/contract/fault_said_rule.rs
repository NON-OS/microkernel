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

//! The line a development kernel gives for a user fault before the process
//! ends on it (`policy::deliver_user_fault`): what it was, where, and how far
//! below the stack pointer, so a stack run past its end reads as one. Pure,
//! so the rule is held on the host (kernel_proofs).

use alloc::format;
use alloc::string::String;

/// How far below the stack pointer a fault still reads as on the stack.
pub(crate) const STACK_REACH: u64 = 1 << 20;

/// The words for a page fault at `addr` with the thread at `rsp`.
pub(crate) fn page(access: &str, present: bool, addr: u64, rsp: u64) -> String {
    let what = if present { "a page it may not use" } else { "no page" };
    let near = if addr < rsp && rsp - addr <= STACK_REACH {
        format!(", {} bytes below its stack pointer", rsp - addr)
    } else {
        String::new()
    };
    format!("{access} of {what} at {addr:#x}{near}")
}

/// The line for a fault of `name` (`pid`, thread `tid`), `what` as `page`
/// or a kind gives it, at `rip` with `rsp`, ending it with `signo`.
pub(crate) fn line(
    name: &str,
    pid: u32,
    tid: u32,
    what: &str,
    rip: u64,
    rsp: u64,
    signo: u8,
) -> String {
    let thread = if tid != pid { format!(" thread {tid:#x}") } else { String::new() };
    format!("[FAULT] {name} pid {pid:#x}{thread}: {what}, rip {rip:#x} rsp {rsp:#x}; ends with signal {signo}")
}

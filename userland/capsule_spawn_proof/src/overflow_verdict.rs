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

//! What the stack guard check (parent/limits.rs) makes of the overflow
//! child (overflow.rs). Pure, so std_pal_proofs holds it.
//!
//! A fault in ring 3 ends the whole NONOS process with 128 plus the signal
//! (src/process/exit/fault_group.rs), and a native process takes no signal
//! handler, so std has no stack overflow handler on an alternate stack to
//! name the overflow, as on Linux, where it prints "has overflowed its
//! stack" and aborts. The thread therefore says MARK once its frames span
//! MARK_AT bytes of its 1 MiB stack, and an end with SIGSEGV after that is
//! the guard below the stack stopping it. A kernel that ended the thread
//! alone would leave the child to check its heap canary and say INTACT.

/// The thread recursed back out, which an endless recursion cannot.
pub const RETURNED: i32 = 11;
/// The thread ended and the canary is intact.
pub const INTACT: i32 = 12;
/// The canary was overwritten: the overflow ran into the heap.
pub const CORRUPTED: i32 = 13;
/// The thread stopped before it had used its stack.
pub const SHALLOW: i32 = 14;
/// The end of a process a fault at an unmapped page ended.
pub const SIGSEGV_END: i32 = 128 + 11;

/// The line the thread prints once it has spent MARK_AT bytes of stack.
pub const MARK: &str = "spawn_proof overflow: the stack is spent";
/// All of the 1 MiB stack but 128 KiB, the room println takes from there
/// with the thread start above the first frame.
pub const MARK_AT: u64 = 1024 * 1024 - 128 * 1024;

/// The verdict for a child that ended with `code` and printed `said`.
pub fn verdict(code: Option<i32>, said: &[u8]) -> Result<String, String> {
    let spent = said.windows(MARK.len()).any(|w| w == MARK.as_bytes());
    match code {
        Some(INTACT) => Ok(
            "the thread ran through its stack and faulted at the guard; the heap canary is intact"
                .into(),
        ),
        Some(SIGSEGV_END) if spent => Ok(format!(
            "the thread spent {} KiB of its stack, then the guard fault ended the process with SIGSEGV, as a fault in ring 3 ends one",
            MARK_AT / 1024
        )),
        Some(SIGSEGV_END) => {
            Err("SIGSEGV before the thread had spent its stack: a fault, not the guard".into())
        }
        Some(CORRUPTED) => Err("the overflow ran past the stack into the heap".into()),
        Some(RETURNED) => Err("an endless recursion returned".into()),
        Some(SHALLOW) => Err("the thread stopped before it had used its stack".into()),
        other => Err(format!("the child exited {other:?}, not with a verdict of its own")),
    }
}

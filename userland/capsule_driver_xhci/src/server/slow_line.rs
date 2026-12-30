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
//! What a slow pass of the loop says, so a caller that went unanswered can
//! be read against it: a request that took `SLOW_MS` or more and less than
//! the late line (late_line.rs), with the time it waited in the inbox before
//! it was taken; a request answered `E_AGAIN` untouched because it came too
//! long ago (came.rs); the sweep and the bring-up of waiting controllers, or
//! the servicing of interrupts, when a pass of either took `SLOW_MS`; and a
//! reply the kernel refused, once for each errno, with the op; and a
//! request whose handlers sent no reply, which the loop answers E_IO. A caller of
//! the kernel default waits 5000 ms, so a slow answer under the late line was
//! said by no one before. Pure, so the proofs read it.

use alloc::format;
use alloc::string::String;

use super::late_line::CALLER_WAIT_MS;

/// The time from which a pass is said.
pub const SLOW_MS: u64 = 2_000;

/// The line for a request of `op` answered `took_ms` after it came, which
/// waited `inbox_ms` of that before it was taken; None under `SLOW_MS`, and
/// past the late line, which says it itself.
pub fn slow(op: u16, took_ms: u64, inbox_ms: u64) -> Option<String> {
    (SLOW_MS..=CALLER_WAIT_MS).contains(&took_ms).then(|| {
        format!("[driver_xhci] op {op:#06x} answered {took_ms} ms after it came, {inbox_ms} ms of it in the inbox\n")
    })
}

/// The line for a request of `op` answered E_AGAIN untouched, `waited_ms`
/// after it came.
pub fn too_late(op: u16, waited_ms: u64) -> String {
    format!("[driver_xhci] op {op:#06x} answered E_AGAIN untouched, {waited_ms} ms after it came\n")
}

/// The line for a request of `op` whose handlers sent no reply, answered
/// E_IO by the loop so its caller does not wait out its time.
pub fn unanswered(op: u16) -> String {
    format!("[driver_xhci] op {op:#06x} built no reply, answered E_IO\n")
}

/// The line for a pass of `what` that took `took_ms`; None under `SLOW_MS`.
pub fn pass(what: &str, took_ms: u64) -> Option<String> {
    (took_ms >= SLOW_MS).then(|| format!("[driver_xhci] {what} took {took_ms} ms\n"))
}

/// The errnos of refused replies said already, as bits of their value.
pub struct Said(u64);

impl Said {
    pub const fn new() -> Self {
        Said(0)
    }

    /// The line for a reply to a request of `op` the kernel refused with
    /// `errno`, the first time that errno is refused.
    pub fn refused(&mut self, op: u16, errno: i64) -> Option<String> {
        let bit = 1u64 << (errno.unsigned_abs() % 64);
        if self.0 & bit != 0 {
            return None;
        }
        self.0 |= bit;
        Some(format!("[driver_xhci] reply to op {op:#06x} refused, errno {errno}\n"))
    }
}

impl Default for Said {
    fn default() -> Self {
        Self::new()
    }
}

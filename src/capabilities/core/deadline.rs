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

//! The timeout of the target calls as a deadline: 0 polls and does not
//! wait, `u64::MAX` waits until the call ends, and any other number of
//! nanoseconds is rounded up to whole milliseconds of the kernel clock, so
//! a wait never ends before the time asked. Pure, so the host tests hold
//! it; the clock reading is the system call layer.

/// What a timeout means at `now_ms`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deadline {
    /// Answer at once.
    Poll(u64),
    /// Wait until this millisecond at the latest.
    At(u64),
    /// Wait until the call ends.
    Never,
}

/// `timeout_ns` from `now_ms`, saturating at the end of the clock.
pub fn deadline(now_ms: u64, timeout_ns: u64) -> Deadline {
    match timeout_ns {
        0 => Deadline::Poll(now_ms),
        u64::MAX => Deadline::Never,
        ns => Deadline::At(now_ms.saturating_add(ns.div_ceil(1_000_000))),
    }
}

/* A deadline counted from the millisecond the call began in, as if it
 * began at its start, ended a wait made late in that millisecond up to a
 * millisecond before its time. It is counted from the nanosecond instead,
 * and rounded up: the first whole millisecond at or past now and timeout. */
/// The same from a clock read in nanoseconds; a poll answers at the
/// millisecond now is in.
pub fn deadline_ns(now_ns: u64, timeout_ns: u64) -> Deadline {
    match timeout_ns {
        0 => Deadline::Poll(now_ns / 1_000_000),
        u64::MAX => Deadline::Never,
        ns => {
            let end = now_ns as u128 + ns as u128;
            Deadline::At(u64::try_from(end.div_ceil(1_000_000)).unwrap_or(u64::MAX))
        }
    }
}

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

//! The time an event was posted, which the kernel writes into its
//! `timestamp_ns` over whatever the poster put there, so an app that times
//! two presses (a double click on a title bar, a word picked in the Terminal)
//! measures when they came, not when it got round to reading them, and no
//! poster can date an event. Nanoseconds since boot on the clock
//! `mk_uptime_ms` reads: the cycle counter ticks past the clock zero at
//! its rate, the two the clock page gives user code (BOOT_TSC, TSC_HZ), so
//! the compositor dates the frame that shows the event on the same clock to
//! the nanosecond. With no rate known, the milliseconds since boot. Proven in
//! kernel_proofs::input_posted_at.

/// The nanoseconds put on an event: `ticks` of a counter at `hz` past the
/// clock zero, or `since_boot_ms` when `hz` is 0; the last representable
/// nanosecond for a time past it, never a wrapped one.
pub(crate) fn posted_ns(ticks: u64, hz: u64, since_boot_ms: u64) -> u64 {
    if hz == 0 {
        return since_boot_ms.saturating_mul(1_000_000);
    }
    u64::try_from(ticks as u128 * 1_000_000_000 / hz as u128).unwrap_or(u64::MAX)
}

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

//! When this CPU timer fires next, and what a firing is: the pure rule,
//! with no hardware in it, so the host can prove it (kernel_proofs).
//!
//! The tick of the scheduler stays at its period: the time slice, the machine
//! clock and the load average count it. Between ticks the timer is armed
//! for the deadline of the earliest sleeper when that comes sooner, so a timed
//! wait ends at its own millisecond and not at the next tick. With a 10 ms
//! tick a frame paced every 16 ms woke at 20, and no app passed 50 frames a
//! second however fast it drew.

/// How early a firing still counts as the tick: the one-shot count is
/// rounded up, but the calibration of the timer can still run a little fast.
pub const EARLY_NS: u64 = 50_000;
/// The soonest the timer is armed after now, so a deadline already passed
/// fires at once rather than never.
pub const SOONEST_NS: u64 = 20_000;
pub const NS_PER_MS: u64 = 1_000_000;

/// A firing at `now`: whether it is the tick of the scheduler, and when the tick
/// after it falls. A tick late by more than a period is not run twice; the
/// next one is a period from now.
pub fn on_fire(now: u64, next_tick: u64, period: u64) -> (bool, u64) {
    if now.saturating_add(EARLY_NS) < next_tick {
        return (false, next_tick);
    }
    let after = next_tick.saturating_add(period);
    (true, if after <= now { now.saturating_add(period) } else { after })
}

/// When to fire next: the tick, or the deadline of a sleeper if that is sooner,
/// and never sooner than `SOONEST_NS` from now.
pub fn next_fire(now: u64, next_tick: u64, sleeper_ms: Option<u64>) -> u64 {
    let sleeper = sleeper_ms.map_or(u64::MAX, |ms| ms.saturating_mul(NS_PER_MS));
    next_tick.min(sleeper).max(now.saturating_add(SOONEST_NS))
}

/// Whether the deadline of a new sleeper comes before the firing already armed,
/// so the timer has to be armed again for it.
pub fn sooner(wake_ms: u64, armed: u64) -> bool {
    wake_ms.saturating_mul(NS_PER_MS) < armed
}

/// Whether a timer armed to fire at `armed` should have fired by `now` and a
/// whole `period` more: then it never will, and has to be armed again.
pub fn overdue(now: u64, armed: u64, period: u64) -> bool {
    now > armed.saturating_add(period)
}

/// The count of the timer for `ns` at `ticks_per_ms`: rounded up so it never
/// fires before the deadline, at least 1, at most what the register holds.
pub fn count(ns: u64, ticks_per_ms: u64) -> u32 {
    let ticks = (ns as u128 * ticks_per_ms as u128).div_ceil(NS_PER_MS as u128);
    ticks.clamp(1, u32::MAX as u128) as u32
}

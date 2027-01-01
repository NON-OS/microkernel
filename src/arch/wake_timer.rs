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

//! Each CPU one-shot timer, which ends a timed sleep at its own deadline
//! instead of at the next tick. x86_64 arms its local APIC timer that way
//! (`x86_64/interrupt/apic/preemption/wake_timer.rs`). aarch64 and riscv64
//! keep a periodic tick: every firing is that of the scheduler, a CPU about to
//! idle has its tick coming, and a sleeper wakes at the next tick.

#[cfg(all(target_arch = "x86_64", feature = "nonos-dev-attest"))]
pub use super::x86_64::interrupt::apic::preemption::wake_timer::armed_ns;
#[cfg(target_arch = "x86_64")]
pub use super::x86_64::interrupt::apic::preemption::wake_timer::{backstop, fired, sleeper};

/// None: the timer of this CPU is periodic, so every firing is the tick.
#[cfg(not(target_arch = "x86_64"))]
pub fn fired() -> Option<bool> {
    None
}

/// This CPU is about to idle: its tick may come later while it does
/// (`aarch64/timer/preemption/rest.rs`).
#[cfg(target_arch = "aarch64")]
pub use super::aarch64::timer::preemption::rest as backstop;
/// The idle wait is over: the tick comes every period again.
#[cfg(target_arch = "aarch64")]
pub use super::aarch64::timer::preemption::resume;

/// Nothing to rearm: a periodic timer is never left unarmed.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub fn backstop() {}

/// Nothing was put off for the idle wait.
#[cfg(not(target_arch = "aarch64"))]
#[inline(always)]
pub fn resume() {}

/// Nothing sooner to arm: the sleeper wakes at the next periodic tick.
#[cfg(not(target_arch = "x86_64"))]
pub fn sleeper(_wake_ms: u64) {}

/// No time to be late against: a periodic timer is not armed for one.
#[cfg(all(not(target_arch = "x86_64"), feature = "nonos-dev-attest"))]
pub fn armed_ns() -> u64 {
    u64::MAX
}

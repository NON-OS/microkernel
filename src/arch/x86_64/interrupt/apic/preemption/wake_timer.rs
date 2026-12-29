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

//! The timer of each CPU, armed one firing at a time by `wake_plan` rule: the
//! scheduler tick at its period, and the deadline of a sleeper between ticks
//! when it comes sooner. A timer that could not be calibrated cannot be
//! armed for a time, so that CPU keeps the periodic tick, as before.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::wake_plan::{count, next_fire, on_fire, overdue, sooner, NS_PER_MS};
use crate::smp::MAX_CPUS;
use crate::sys::apic::{arm_oneshot, setup_oneshot};

/// Per CPU: whether its timer is one-shot, its rate in ticks per
/// millisecond, when its next scheduler tick falls and when it is armed to
/// fire, in nanoseconds of the clock of the machine.
static ONESHOT: [AtomicBool; MAX_CPUS] = [const { AtomicBool::new(false) }; MAX_CPUS];
static TICKS_PER_MS: [AtomicU64; MAX_CPUS] = [const { AtomicU64::new(0) }; MAX_CPUS];
static NEXT_TICK: [AtomicU64; MAX_CPUS] = [const { AtomicU64::new(0) }; MAX_CPUS];
static ARMED: [AtomicU64; MAX_CPUS] = [const { AtomicU64::new(u64::MAX) }; MAX_CPUS];
static PERIOD_NS: AtomicU64 = AtomicU64::new(0);

fn cpu() -> usize {
    (crate::smp::cpu_id() as usize).min(MAX_CPUS - 1)
}

/// Starts this CPU timer one-shot at `hz` ticks a second. False when it
/// could not be calibrated; the caller then runs it periodic.
pub fn start(hz: u32) -> bool {
    let ticks_per_ms = setup_oneshot();
    if ticks_per_ms == 0 || hz == 0 {
        return false;
    }
    let period = 1_000_000_000 / hz as u64;
    PERIOD_NS.store(period, Ordering::Relaxed);
    let c = cpu();
    TICKS_PER_MS[c].store(ticks_per_ms, Ordering::Relaxed);
    let now = crate::time::now_ns();
    NEXT_TICK[c].store(now.saturating_add(period), Ordering::Relaxed);
    ONESHOT[c].store(true, Ordering::Release);
    arm(c, now, now.saturating_add(period));
    true
}

fn arm(c: usize, now: u64, at: u64) {
    ARMED[c].store(at, Ordering::Relaxed);
    arm_oneshot(count(at.saturating_sub(now), TICKS_PER_MS[c].load(Ordering::Relaxed)));
}

/// The timer of this CPU fired. Arms it for what is due next, before the handler
/// runs, since a tick may switch away and not come back here for a while.
/// None when the timer of this CPU is periodic; else whether this firing is the
/// the tick of scheduler, not only the deadline of a sleeper.
pub fn fired() -> Option<bool> {
    let c = cpu();
    if !ONESHOT[c].load(Ordering::Acquire) {
        return None;
    }
    let now = crate::time::now_ns();
    let period = PERIOD_NS.load(Ordering::Relaxed);
    let (tick, next_tick) = on_fire(now, NEXT_TICK[c].load(Ordering::Relaxed), period);
    NEXT_TICK[c].store(next_tick, Ordering::Relaxed);
    let now_ms = now / NS_PER_MS;
    let mut sleeper = crate::sched::scheduler::process::next_wake(now_ms);
    if crate::process::scheduler::dispatch::try_wake::deferred_pending() {
        sleeper = Some(sleeper.map_or(now_ms + 1, |s| s.min(now_ms + 1)));
    }
    arm(c, now, next_fire(now, next_tick, sleeper));
    Some(tick)
}

/// The backstop, from the idle path: a timer whose armed firing is a whole
/// period past did not fire (a zero count, a masked entry), and nothing
/// else would ever arm it again, so it is armed to fire now.
pub fn backstop() {
    let _irq = crate::interrupts::disable_interrupts_guard();
    let c = cpu();
    if !ONESHOT[c].load(Ordering::Acquire) {
        return;
    }
    let now = crate::time::now_ns();
    if overdue(now, ARMED[c].load(Ordering::Relaxed), PERIOD_NS.load(Ordering::Relaxed)) {
        arm(c, now, now);
    }
}

/// When the timer of this CPU is armed to fire, in nanoseconds of the clock
/// of the machine; `u64::MAX` for none. For the line of a development
/// kernel that says a CPU held interrupts off (interrupts/timer/held_off.rs).
#[cfg(feature = "nonos-dev-attest")]
pub fn armed_ns() -> u64 {
    ARMED[cpu()].load(Ordering::Relaxed)
}

/// A process on this CPU sleeps until `wake_ms`: the timer is armed sooner
/// for it when its deadline comes before the next firing. Called with
/// interrupts off, so the CPU cannot change under it.
pub fn sleeper(wake_ms: u64) {
    let c = cpu();
    if !ONESHOT[c].load(Ordering::Acquire) || !sooner(wake_ms, ARMED[c].load(Ordering::Relaxed)) {
        return;
    }
    let now = crate::time::now_ns();
    arm(c, now, next_fire(now, NEXT_TICK[c].load(Ordering::Relaxed), Some(wake_ms)));
}

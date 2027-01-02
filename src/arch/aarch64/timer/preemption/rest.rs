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

//! An idle CPU rests through its ticks. Woken 100 times a second to find
//! nothing to run, a core never stays in WFI long enough to save anything.
//!
//! The boot CPU keeps every tick: it counts the clock of the machine, and its
//! sweep is what ends the timed sleep of a process on any CPU. Another CPU
//! hears of new work by IPI (`scheduler::selection::on_cpu_wake`), so its
//! tick while idle is only the net under a wake that was missed. It is
//! stretched, not stopped, which keeps that net.
//!
//! The first CPU online after the boot CPU stands in for its sweep, as the
//! boot CPU has its interrupts masked for long at times. The stand-in rests
//! through one tick at most, so a sleep then ends two ticks late and not when
//! some CPU happens to have rested enough. Each CPU tells from who is online
//! whether it is the one, so the CPUs have nothing to agree on, and one that
//! did not start is passed over.

use core::sync::atomic::{AtomicU64, Ordering};

use super::handler::TICK_PERIOD_NS;
use super::rest_rule::{behind, stretched};
use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::cpu::id::cpu_id;
use crate::arch::aarch64::cpu::instruction_barrier;
use crate::arch::aarch64::timer::generic::{current_count, nanoseconds_to_ticks};
use crate::arch::aarch64::timer::PhysicalTimer;
use crate::process::accounting::idle_ticks_passed;
use crate::process::scheduler::selection::on_cpu_settle::is_leaving;

/// The longest a resting CPU goes without looking at the run queue.
const REST_NS: u64 = 100_000_000;

/// When the tick a resting CPU put off was due; 0 while it is not resting.
/// Only the CPU itself touches its slot.
static DUE: [AtomicU64; MAX_CPUS] = [const { AtomicU64::new(0) }; MAX_CPUS];

/// The end of the rest begun since the last tick of this CPU; 0 for none. An
/// interrupt that ends the wait does not move it: woken each 50 ms, a CPU
/// would begin a new rest each time and never tick.
static UNTIL: [AtomicU64; MAX_CPUS] = [const { AtomicU64::new(0) }; MAX_CPUS];

/// This CPU goes idle: its next tick may come later.
pub fn rest() {
    let _irq = crate::interrupts::disable_interrupts_guard();
    let cpu = cpu_id();
    // A pid this CPU is leaving is let go at its next tick, and no CPU can
    // run it before.
    if cpu == 0 || !PhysicalTimer::is_armed() || is_leaving() {
        return;
    }
    let (due, now) = (PhysicalTimer::get_compare_value(), current_count());
    let until = match UNTIL[cpu].load(Ordering::Relaxed) {
        // From its last tick, when it last looked, and not from now.
        0 if stands_in(cpu) => due.saturating_add(nanoseconds_to_ticks(TICK_PERIOD_NS)),
        0 => now.saturating_add(nanoseconds_to_ticks(REST_NS)),
        begun => begun,
    };
    if let Some(late) = stretched(due, now, until.saturating_sub(now)) {
        UNTIL[cpu].store(late, Ordering::Relaxed);
        DUE[cpu].store(due, Ordering::Relaxed);
        move_tick(late);
    }
}

/// Whether no CPU between the boot CPU and `cpu` is online.
fn stands_in(cpu: usize) -> bool {
    !(1..cpu).any(crate::smp::cpu_is_online)
}

/// This CPU has work again: the ticks it slept through are idle time, and
/// the next comes when it would have.
pub fn resume() {
    let _irq = crate::interrupts::disable_interrupts_guard();
    let due = DUE[cpu_id()].swap(0, Ordering::Relaxed);
    if due != 0 {
        let (missed, next) = behind(due, current_count(), nanoseconds_to_ticks(TICK_PERIOD_NS));
        idle_ticks_passed(missed);
        move_tick(next);
    }
}

/// The timer fired. Had this CPU been resting, the ticks before this one,
/// which the handler charges itself, are idle time.
pub(super) fn fired() {
    UNTIL[cpu_id()].store(0, Ordering::Relaxed);
    let due = DUE[cpu_id()].swap(0, Ordering::Relaxed);
    if due != 0 {
        let (missed, _) = behind(due, current_count(), nanoseconds_to_ticks(TICK_PERIOD_NS));
        idle_ticks_passed(missed.saturating_sub(1));
    }
}

/// The timer may be firing with its interrupt masked. The barrier sees it
/// quiet before the mask opens: a FIQ taken with no source left raising it
/// reads as one nobody can explain.
fn move_tick(at: u64) {
    PhysicalTimer::set_compare_value(at);
    instruction_barrier();
}

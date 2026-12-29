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

//! Timer interrupt entry points: `on_timer_interrupt` stamps the per-CPU
//! tick, advances the clock on CPU 0, ticks and wakes sleepers;
//! `on_timer_fire` splits ticks from wake-only firings; user ticks preempt.

pub fn on_timer_interrupt() {
    /*
     * Per-CPU evidence that this CPU takes interrupts at all. The tick counter
     * below is one global, so a machine whose boot CPU ticks happily while its
     * application processors never take an interrupt reads exactly like a
     * healthy one. This field was declared for the purpose and nothing ever
     * wrote it, which is why a CPU that had stopped answering could only be
     * inferred, two subsystems away, from a shootdown that timed out.
     */
    crate::smp::percpu::current()
        .last_tick_tsc
        .store(crate::arch::read_time_counter(), core::sync::atomic::Ordering::Relaxed);
    /*
     * Only the boot CPU keeps the clock of the machine; see `clock`.
     */
    // Stamped for the others to see, and the others looked at (stall.rs).
    super::stall::on_tick(crate::time::now_ns());
    let counts = crate::smp::cpu_id() == 0;
    if counts {
        super::clock::advance();
    }
    crate::sched::tick();
    #[cfg(feature = "input-probe-inject")]
    crate::kernel_core::surface_registry::inject::on_tick();
    // The legacy in-kernel network stack runs its retransmit/timeout
    // wheel from the timer tick. The microkernel has no in-kernel
    // sockets; capsule-side networking, when present, drives its own
    // timers via IPC.
    crate::sched::scheduler::process::check_sleeping_processes();
    crate::process::scheduler::dispatch::try_wake::drain_deferred();

    if counts {
        super::clock::paced_work();
    }

    switch_if_due();
}

/// Switches away when a reschedule is pending and the interrupt came from
/// user mode. Only such an interrupt may switch: kernel code here holds
/// plain spin locks with interrupts open, and a switch taken inside one
/// hands the CPU to a task whose resume takes the same lock: on one
/// processor that spin never ends, as runG7 hung in the paging manager. A
/// kernel path waits by yielding, which picks up the pending request.
fn switch_if_due() {
    let from_user =
        crate::smp::percpu::current().tick_from_user.load(core::sync::atomic::Ordering::Relaxed);
    if from_user
        && crate::smp::preempt_enabled()
        && crate::sched::scheduler::preemption::need_reschedule()
    {
        crate::sched::scheduler::preemption::clear_reschedule();
        let _ = crate::process::scheduler::contract::switch(
            crate::process::scheduler::contract::SwitchIntent::Preempt,
        );
    }
}

pub fn tick() {
    on_timer_interrupt();
}

/// A timer interrupt, from whichever entry took it. On x86_64 each CPU
/// timer is one-shot (wake_timer) and is re-armed here, before the work, for
/// what comes next; a firing that is the deadline of only a sleeper sweeps the
/// sleepers and counts no tick. Elsewhere every firing is the tick.
pub fn on_timer_fire() {
    if crate::arch::wake_timer::fired() == Some(false) {
        return on_wake_interrupt();
    }
    on_timer_interrupt();
}

/// A timer firing between ticks, for the deadline of a sleeper: the sweep that
/// wakes it, and nothing a tick counts (time slice, clock, load average).
pub fn on_wake_interrupt() {
    wake_due();
    switch_if_due();
}

/// The sleepers past their deadline woken, the deferred wakes taken, and a
/// reschedule asked for when one woken outranks what runs here. A periodic
/// timer (aarch64, riscv64) runs it at every tick, since there each tick is
/// also when a timed sleep ends (arch::wake_timer).
pub fn wake_due() {
    crate::sched::scheduler::process::check_sleeping_processes();
    crate::process::scheduler::dispatch::try_wake::drain_deferred();
    // A sleeper it woke that outranks what runs here switches in now, as
    // at a tick, rather than at the next tick up to 10 ms on.
    crate::sched::scheduler::preemption::wake_check();
}

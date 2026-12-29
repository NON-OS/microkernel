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

//! The readings are taken where the kernel sleeps, wakes and runs a wait,
//! and the record is named on every CPU; read from the source as it ships.

const SLEEP: &str = include_str!("../../../../src/process/scheduler/dispatch/sleep_enter.rs");
const SWEEP: &str = include_str!("../../../../src/process/scheduler/dispatch/sweep.rs");
const YIELD: &str = include_str!("../../../../src/process/scheduler/preemption/yield_impl.rs");
const READING: &str = include_str!("../../../../src/process/scheduler/dispatch/wait_reading.rs");
const BASELINE: &str = include_str!("../../../../src/kernel_core/init/platform/baseline.rs");
const GO_LIVE: &str = include_str!("../../../../src/smp/ap/go_live.rs");
const STEAL: &str = include_str!("../../../../src/arch/x86_64/hypervisor/steal.rs");
const STATS: &str = include_str!("../../../../src/process/scheduler/cpu_stats.rs");

#[test]
fn a_wait_is_read_as_it_sleeps_is_woken_and_runs() {
    let insert = SLEEP.find("SLEEPING_PROCESSES.write().insert(pid, wake_time_ms);").unwrap();
    assert!(SLEEP[insert..].contains("super::wait_reading::slept(pid, wake_time_ms);"));
    assert!(SWEEP.contains(
        "if super::sweep_step::due((pid, wt), take, try_wake_due, keep) {\n            super::wait_reading::woken(pid);"
    ));
    let switch = YIELD.find("contract_switch(SwitchIntent::Yield)").unwrap();
    let closed = switch + YIELD[switch..].find("});").unwrap();
    assert!(
        YIELD[closed..].contains("super::super::dispatch::ran_here();"),
        "outside the closure, interrupts open"
    );
}

#[test]
fn a_late_wait_is_said_once_with_the_steal_of_its_cpu() {
    assert!(READING.contains("if !crate::arch::cpu::interrupts_enabled() {\n        return;"));
    assert!(READING
        .contains("s.pid.compare_exchange(pid, 0, Ordering::AcqRel, Ordering::Relaxed).is_err()"));
    assert!(READING.contains(
        "stolen_ns: now.filter(|_| at_sleep != NONE).map(|n| n.saturating_sub(at_sleep)),"
    ));
    assert!(READING
        .contains("if !said(&late(&r)) || LINES.fetch_add(1, Ordering::Relaxed) >= SAID_LINES {"));
    assert!(
        READING.contains("let at = crate::time::now_ns().max(1);\n        let _ = s.woken_ns.compare_exchange(0, at,"),
        "the first wake is kept"
    );
}

#[test]
fn every_cpu_names_its_record_and_the_counts_are_read_back() {
    let hv = BASELINE.find("crate::arch::report_hypervisor();").unwrap();
    assert!(BASELINE[hv..].contains("crate::arch::steal::register_this_cpu();"));
    assert!(GO_LIVE.contains("crate::arch::steal::register_this_cpu();"));
    assert!(STEAL.contains("if !offers(cpuid(leaf).0) {\n        return false;"));
    assert!(STEAL.contains(
        "unsafe { wrmsr(MSR_STEAL_TIME, value) };\n    NAMED[cpu].store(true, Ordering::Release);"
    ));
    assert!(STATS.contains("steal_time: stolen_ms(None),"));
    assert!(STATS.contains("CpuStats { steal_time: stolen_ms(Some(cpu)), ..*self }"));
}

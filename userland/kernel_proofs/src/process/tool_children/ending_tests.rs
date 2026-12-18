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

//! The ending flag of a group (adr/0006-clang-lld-image-bound-tool-children.md,
//! the backstop): the kernel text keeps the order `ending_race_tests.rs`
//! proves, flags the leader first, never flags init or a group whose tables
//! a CPU holds, and never resumes a flagged record.

use super::super::local_build::{at, body};

const ENDING: &str = include_str!("../../../../../src/process/core/ending.rs");
const ENTERED: &str = include_str!("../../../../../src/process/core/entered.rs");
const DEAD: &str = include_str!("../../../../../src/process/scheduler/selection/dead.rs");
const ENDED: &str = include_str!("../../../../../src/process/exit/ended_flagged.rs");
const LOOP: &str = include_str!("../../../../../src/userspace/init/supervisor/loop_impl.rs");
const AARCH64: &str = include_str!("../../../../../src/arch/aarch64/context/switch/first_entry.rs");
const RISCV64: &str = include_str!("../../../../../src/arch/riscv64/context/switch/first_entry.rs");
const PRIORITY: &str = include_str!("../../../../../src/userspace/init/instance_spawn/priority.rs");

#[test]
fn the_kernel_flags_before_it_counts_and_init_swaps_before_it_scans() {
    let flag = body(ENDING, "pub(crate) fn flag_group(");
    assert!(at(flag, "fetch_or(ENDING") < at(flag, "UNSCANNED.fetch_add("));
    let leader = at(flag, "if p.pid == group {");
    let fenced = at(flag, "fence(Ordering::SeqCst);");
    assert!(leader < fenced && fenced < at(flag, "p.pid != group && p.thread_group_id() == group"));
    assert!(flag.contains("if exempt(pcb) {"), "init is never flagged");
    assert!(body(ENDING, "fn exempt(").contains("pcb.pid <= 1 || pcb.thread_group_id() <= 1"));
    assert!(at(flag, "UNSCANNED.fetch_add(") < at(flag, "raise_for_ending()"), "init raised");
    for kept_out in ["Vec", "collect", "get_all_processes", "state.lock()", "wake_process("] {
        assert!(!flag.contains(kept_out), "the switch path: {kept_out}");
    }
    let end = body(ENDED, "pub(crate) fn end_flagged(");
    assert!(at(end, "begin_scan()") < at(end, "get_all_processes()"));
    assert!(end.contains("members.iter().chain(leaders.iter())"), "the leader last");
    let keep = at(end, "let keep = pcb.parent_pid() != 0;");
    assert!(keep < at(end, "end_record(pcb, ENTRY_FAILED, true, keep)"), "an orphan is not kept");
}

#[test]
fn a_failed_entry_flags_its_group_and_stores_no_dead_state() {
    for arch in [AARCH64, RISCV64] {
        let late = body(arch, "pub(super) fn mark_failed(");
        assert!(late.contains("pcb.mark_failed_on_tables();"), "tables loaded: no teardown");
    }
    let f = body(ENTERED, "pub(crate) fn mark_failed(");
    assert!(f.contains(
        "if !super::ending::flag_group(self) {\n            self.mark_failed_on_tables();"
    ));
}

#[test]
fn a_flagged_record_is_dead_on_one_cpu_and_many() {
    let f = body(DEAD, "pub(crate) fn is_dead(");
    assert!(at(f, "is_ending(&pcb)") < at(f, "super::on_cpu::TRACKED\n"));
    assert!(
        !f.contains("if !super::on_cpu::TRACKED || pid == 0"),
        "the flag is read on one CPU too"
    );
}

#[test]
fn init_is_raised_by_a_try_and_scans_each_pass() {
    let raise = body(PRIORITY, "pub(crate) fn raise_for_ending(");
    assert!(raise.contains("try_wake_process(pid)") && !raise.contains("sched::wake_process"));
    assert!(body(PRIORITY, "pub(super) fn restore(")
        .contains("if !crate::process::core::ending::unscanned() {"));
    assert!(LOOP.contains("let want = crate::process::core::ending::unscanned()"));
    let scan = at(LOOP, "if crate::process::exit::end_flagged() {\n            boosted = true;");
    assert!(scan < at(LOOP, "super::park::park();"), "a raise is lowered on the next idle pass");
}

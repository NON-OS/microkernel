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

//! The tool mark, made and written where the kernel makes and writes it
//! (adr/0006-clang-lld-image-bound-plan-run.md), beside start_glue_tests.rs,
//! which is near its bound: `tool` and `started_by` written in
//! tool_finish.rs alone, before the pid is queued; a `ToolStart` made in
//! spec.rs alone; the kernel named as the starter by the self-test alone.

use super::{at, body, lines_with};

const INSTALL: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const FINISH: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs"
);
const RUN: &str = include_str!("../../../../../src/userspace/tool_capsules/run.rs");
const SPEC: &str = include_str!("../../../../../src/userspace/tool_capsules/spec.rs");

#[test]
fn the_tool_mark_is_written_in_tool_finish_alone_before_the_queue() {
    const FINISHER: &str = "kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs";
    for what in [".tool.store(", ".started_by.lock() =", ".tool_tree.lock() ="] {
        for (file, line) in lines_with(what) {
            let copy = file == "process/core/pcb_hold.rs"
                && line.trim().trim_start_matches('*').starts_with("self.");
            assert!(file == FINISHER || copy, "{file} writes {what}: {line}");
        }
    }
    let mark = body(FINISH, "pub(super) fn mark(");
    assert!(mark.contains("p.hold.tool.store(true, Ordering::Release);"));
    assert!(mark.contains("*p.hold.started_by.lock() = Some(tool.started_by);"));
    assert!(mark.contains("*p.hold.tool_tree.lock() = Some(tool.tree);"), "the signed tree");
    assert!(mark.contains("*p.hold.file_root.lock() = Some(run_root(tool.tree.tree, boot, n));"));
    let finish = body(INSTALL, "fn finish(");
    let record = at(finish, "params.gate.record(pid);");
    let written = at(finish, "super::tool_finish::mark(&params.start, pid)?;");
    assert!(record < written && written < at(finish, "crate::sched::add_to_run_queue(pid);"));
}

/// A pid gone from the table before its record is written refuses the
/// start, `SpawnError::Killed`, so install tears it down and never queues a
/// tool unmarked or a holder unrecorded.
#[test]
fn the_record_of_a_start_fails_closed_for_a_pid_gone() {
    let mark = body(FINISH, "pub(super) fn mark(");
    assert!(
        mark.starts_with("pub(super) fn mark(start: &Start, pid: u32) -> Result<(), SpawnError> {")
    );
    let found = at(mark, "PROCESS_TABLE.find_by_pid(pid).ok_or(SpawnError::Killed)?;");
    for write in ["record_holder(", "file_root.lock()", "tool.store("] {
        assert!(found < at(mark, write), "{write} before the pid is found");
    }
    assert!(!mark.contains("else { return }"), "a pid not found returns quietly");
    assert!(mark.trim_end().ends_with("Ok(())"));
}

#[test]
fn the_kernel_starts_a_tool_in_the_self_test_alone() {
    let kernel = lines_with("StartedBy::Kernel");
    assert_eq!(kernel.len(), 1, "{kernel:?}");
    assert_eq!(kernel[0].0, "userspace/tool_capsules/run.rs");
    let gate = "#[cfg(feature = \"nonos-tool-selftest\")]\npub fn run_embedded_for_kernel(";
    assert!(RUN.contains(gate), "the kernel start exists only in a self-test build");
    let selftest = body(RUN, "pub fn run_embedded_for_kernel(");
    assert!(
        selftest.contains("spawn(&embedded(name)?, argv, StartEnv::default(), StartedBy::Kernel)")
    );
    let named = body(RUN, "pub fn run_named(");
    assert!(
        named.contains("spawn(&tool, argv, env, StartedBy::Caller)") && !named.contains("Kernel")
    );
    let made = lines_with("ToolStart {");
    let made: Vec<_> = made.iter().filter(|(_, l)| !l.contains("struct ToolStart")).collect();
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0].0, "userspace/tool_capsules/spec.rs");
    assert!(SPEC.contains("tree_of_name(self.name).map(|tree| ToolStart { tree, started_by: by })"));
}

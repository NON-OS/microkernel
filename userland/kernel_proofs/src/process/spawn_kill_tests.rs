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

//! A kill that lands while a capsule is being spawned. Teardown runs at once
//! and drops the names the process had so far; every later step of the spawn
//! publishes into a zombie. These hold the kernel to the protocol that makes
//! the spawn whole with respect to the kill: the process is marked as
//! installing before anything can see it, finalize leaves a marked process
//! and its pid alone, and the spawn reads the state only after its last
//! publish, takes back what came late, and clears the mark last.

const CREATE: &str = include_str!("../../../../src/process/core/table/create.rs");
const CREATE_COPY: &str = include_str!("../../../../src/process/core/table/create_copy.rs");
const INSTALLING: &str = include_str!("../../../../src/process/core/installing.rs");
const FINALIZE: &str = include_str!("../../../../src/process/exit/finalize.rs");
const TEARDOWN: &str = include_str!("../../../../src/process/exit/teardown.rs");
const INSTALL: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const SETTLE: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/settle.rs"
);

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("no {head}"));
    &src[at..at + src[at..].find("\n}\n").expect("no end")]
}

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("no {what}"))
}

#[test]
fn the_mark_is_on_the_pcb_before_the_table_holds_it() {
    assert!(body(CREATE_COPY, "pub(crate) fn create_installing(").contains("::INSTALLING"));
    let flagged = body(CREATE, "fn create_flagged(");
    assert!(
        at(flagged, "pcb.flags.fetch_or(flags") < at(flagged, "super::enter::enter(pcb,"),
        "a kill can reach the pid only once it is in the table"
    );
    assert!(body(INSTALLING, "pub(crate) fn is_installing(").contains("& INSTALLING != 0"));
}

#[test]
fn finalize_leaves_a_process_still_being_installed() {
    let f = body(FINALIZE, "pub(super) fn finalize_teardown(");
    let check = at(f, "installing::is_installing(&pcb)");
    let requeue = at(&f[check..], "super::pending::enqueue(pid);\n        return;");
    assert!(requeue < at(&f[check..], "}"), "a marked process is queued again, untouched");
    for step in ["release_names(pid, &pcb)", "lifecycle::release(&pcb)", "terminate_process(pid)"] {
        assert!(check < at(f, step), "the mark is read before {step}");
    }
}

#[test]
fn the_spawn_creates_the_process_marked_and_ends_through_settle() {
    let run = body(INSTALL, "pub(crate) fn spawn_measured(");
    assert!(run.contains("create_installing("), "the process is created marked");
    assert!(!run.contains("create_process_with_parent("));
    let after = &run[at(run, "Phase::ProcessCreated")..];
    for line in after.lines().filter(|l| l.trim_start().starts_with("return ")) {
        assert!(line.contains("settle::settle(pid"), "an early return skips settle: {line}");
    }
    assert!(after.trim_end().ends_with("super::settle::settle(pid, outcome)"));
}

#[test]
fn every_late_publish_comes_before_the_state_is_read() {
    let finish = body(INSTALL, "fn finish(");
    for publish in [
        "adopt_endpoint(",
        "own_inboxes::register(pid, params.stdio)",
        "allocate_kernel_stack(pid)",
        "register_endpoint(params.name",
        "params.gate.record(pid)",
        "add_to_run_queue(pid)",
    ] {
        assert!(finish.contains(publish), "{publish} is one of the steps settle follows");
    }
    let settle = body(SETTLE, "pub(super) fn settle(");
    let read = at(settle, "ended(pid)");
    assert!(read < at(settle, "take_back(pid)"));
    assert!(read < at(settle, "installing::installed(pid)"), "the mark goes last");
    let back = body(SETTLE, "fn take_back(");
    for undo in [
        "unregister_endpoints_for_pid(pid)",
        "remove_from_run_queue(pid)",
        "defer_kernel_stack_release(pid)",
    ] {
        assert!(back.contains(undo), "settle takes back {undo}");
    }
    let ended = body(SETTLE, "fn ended(");
    assert!(ended.contains("pcb.state.lock()"), "the state is read under its lock");
}

#[test]
fn a_spawn_whose_child_exits_before_settle_succeeds_and_a_broken_step_is_killed() {
    let settle = body(SETTLE, "pub(super) fn settle(");
    assert!(
        settle.trim_end().ends_with("installing::installed(pid);\n    outcome"),
        "a child that ran and exited before the read is not a failed spawn"
    );
    assert!(!settle.contains("SpawnError::"), "settle names no failure of its own");
    let run = body(INSTALL, "pub(crate) fn spawn_measured(");
    let failed = &run[at(run, "Err(e) => {\n            // ")..];
    let read = at(failed, "super::settle::ended(pid) { SpawnError::Killed } else { e }");
    assert!(
        read < at(failed, "crate::process::exit::teardown(pid, SPAWN_FAILED, false)"),
        "a step broken by a kill is told from a failed step before the spawn tears it down"
    );
}

#[test]
fn teardown_writes_the_zombie_before_it_drops_anything() {
    let t = body(TEARDOWN, "pub(super) fn end_record(");
    let zombie = at(t, "*pcb.state.lock() = ProcessState::Zombie(exit_code)");
    for drop in
        ["release_names(pid, pcb)", "defer_kernel_stack_release(pid)", "remove_from_run_queue(pid)"]
    {
        assert!(zombie < at(t, drop), "settle's read relies on the zombie preceding {drop}");
    }
}

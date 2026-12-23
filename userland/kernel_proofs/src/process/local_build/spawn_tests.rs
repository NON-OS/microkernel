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

//! The local form of MkProcSpawn: proved by this machine's enrolled root
//! alone, chosen by an empty certificate, and installed with everything
//! that holds the child written before it is queued.

use super::{at, body};

const RUN: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/local.rs"
);
const FINISH: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs"
);

#[test]
fn the_mark_root_caps_and_record_are_written_before_the_child_is_queued() {
    let finish = body(FINISH, "pub(super) fn finish(");
    let queued = at(finish, "crate::sched::add_to_run_queue(pid);");
    for step in [
        "install_caps::install_caps(pid, params.caps, params.caps, &mask)?",
        "record_attested(pid, measurement, caps, authority)",
        "crate::process::mark_local_build(pid, params.root.clone())",
        "super::admit::argv_held(crate::process::set_argv(pid, params.argv.clone()))?;",
    ] {
        assert!(at(finish, step) < queued, "{step} comes after the child may run");
    }
    let mark = at(finish, "record_attested(");
    assert!(!finish[mark..queued].contains('?'), "a step between the mark and the queue can fail");
    // Created marked and ended through settle, as any spawn (spawn_kill_tests).
    let run = body(RUN, "pub(crate) fn run(");
    assert!(run.contains("create_installing("));
    assert!(run.contains("Some(params.parent)"), "parented to the calling process, never a thread");
    assert!(run.trim_end().ends_with("super::settle::settle(pid, outcome)"));
    // No service endpoint, reply endpoint or namespace: a client and no more.
    for absent in
        ["register_endpoint(", "adopt_endpoint(", "claim_reply_name(", "record_namespace("]
    {
        assert!(!RUN.contains(absent) && !FINISH.contains(absent), "a local build gets {absent}");
    }
}

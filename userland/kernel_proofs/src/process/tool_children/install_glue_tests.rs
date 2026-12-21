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

//! The kernel text of the install check the model in `install_tests.rs`
//! proves: the parent the child entered under, read under its state lock,
//! at every install after the insert and before the child can run.

use super::super::local_build::{at, body};

const LIVE: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/parent_live.rs"
);
const SITES: [(&str, &str, &str, &str); 3] = [
    (
        "install.rs",
        include_str!(
            "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
        ),
        "fn finish(",
        "add_to_run_queue(pid)",
    ),
    (
        "local.rs",
        include_str!(
            "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/local.rs"
        ),
        "pub(crate) fn run(",
        "local_finish::finish((image, verdict), params, pid)",
    ),
    (
        "copy.rs",
        include_str!(
            "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs"
        ),
        "pub(crate) fn run(",
        "|()| finish((image, verdict), params, pid)",
    ),
];

#[test]
fn the_parent_is_read_under_its_state_lock_and_a_dead_one_refuses() {
    let f = body(LIVE, "pub(super) fn live(");
    assert!(f.contains("let state = record.state.lock();"));
    assert!(f.contains("ProcessState::Zombie(_) | ProcessState::Terminated(_)"));
    assert!(f.contains("PROCESS_TABLE.find_by_pid(parent).ok_or(SpawnError::Killed)?"));
    assert!(f.contains("if parent == 0 {\n        return Ok(());"));
    assert!(f.contains("if ended || child.parent_pid() != parent {"), "the entered parent");
    assert!(!f.contains(".map(|c| c.parent_pid())"), "never the parent the record names");
}

#[test]
fn every_install_checks_the_parent_after_the_insert_and_before_it_runs() {
    for (name, src, head, runs) in SITES {
        let f = body(src, head);
        let check = at(f, "super::parent_live::live(pid, parent)");
        assert!(at(f, "place::kept(") < check, "{name}");
        assert!(check < at(f, runs), "{name}: checked before it can run");
    }
}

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

//! The box of a task is the one agentproof_policy makes of the same policy as a
//! file a person writes, and its folder rule keeps every sealed test out.

use agent_graph::boxed::{compile, writable};

use crate::fixture::{graph, CLI, CORE};

#[test]
fn the_box_word_names_the_worktree_folders() {
    let g = graph();
    let cli = compile(&g.tasks[usize::from(CLI)]).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(cli.word, b"allow:/tmp/wt/src/cli,/tmp/wt/tests/cli");
}

#[test]
fn the_box_hash_is_the_policy_files() {
    let g = graph();
    let file = b"nonos-box 1\nbase folders\nwrite /tmp/wt/tests/cli\nwrite /tmp/wt/src/cli\nnetwork none\n";
    let policy = agentproof_policy::parse(file).unwrap_or_else(|e| panic!("{}", e.why));
    let by_file = agentproof_policy::compile(&policy).unwrap_or_else(|why| panic!("{why}"));
    let by_task = compile(&g.tasks[usize::from(CLI)]).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(by_task.hash, by_file.hash);
    assert_eq!(by_task.word, by_file.word);
}

#[test]
fn no_task_may_write_a_sealed_test() {
    let g = graph();
    for t in &g.tasks {
        for s in &g.seals {
            assert!(!writable(t, &s.path), "{:?} may write {:?}", t.id, s.path);
        }
    }
}

#[test]
fn a_task_writes_inside_its_folders_only() {
    let g = graph();
    let core = &g.tasks[usize::from(CORE)];
    assert!(writable(core, b"src/adder/__init__.py"));
    assert!(writable(core, b"src/adder"));
    assert!(!writable(core, b"src/adderx/a.py"));
    assert!(!writable(core, b"src/cli/main.py"));
    assert!(!writable(core, b"tests/sealed/test_add.py"));
}

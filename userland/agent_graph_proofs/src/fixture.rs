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

//! A two-task graph, a tiny adder and its command line, and the log of a
//! run of it that ships. Tasks sort by id, so `cli` is task 0 and `core` 1.

use agent_graph::event::{Event, Log, Record, Verdict};
use agent_graph::hash::{file, hex};
use agent_graph::replay::Project;
use agent_graph::{parse, Graph, PROJECT};

pub const PROMPT: &[u8] = b"a command line tool that adds two numbers";
pub const TEST_ADD: &[u8] =
    b"from adder import add\n\ndef test_add():\n    assert add(2, 3) == 5\n";
pub const TEST_CLI: &[u8] = b"import subprocess\n\ndef test_cli():\n    assert subprocess.run(['adder', '2', '3'], capture_output=True).stdout == b'5\\n'\n";
pub const CLI: u16 = 0;
pub const CORE: u16 = 1;
pub const APPROVER: [u8; 32] = [7; 32];

fn h(bytes: &[u8]) -> String {
    String::from_utf8(hex(&file(bytes)).to_vec()).unwrap_or_default()
}

/// The file of the fixture graph.
pub fn text() -> String {
    format!(
        "nonos-taskgraph 1
# a tiny CLI that adds numbers
project adder
prompt {}
seal tests/sealed/test_add.py {}
seal tests/sealed/test_cli.py {}
role planner deepseek-r1-distill-qwen-7b
role coder qwen2.5-coder-7b
role tester qwen3-4b
role reviewer deepseek-coder-6.7b
budget nox 100
budget tokens 1000000
budget wall 3600
budget attempts 12
task core the add function
writes core src/adder
proves core tests/sealed/test_add.py
limit core nox 40
limit core tokens 200000
limit core wall 600
limit core attempts 3
task cli the command line around it
after cli core
writes cli src/cli
writes cli tests/cli
proves cli tests/sealed/test_cli.py
limit cli nox 60
limit cli tokens 200000
limit cli wall 600
limit cli attempts 3
",
        h(PROMPT),
        h(TEST_ADD),
        h(TEST_CLI)
    )
}

pub fn graph() -> Graph {
    match parse(text().as_bytes()) {
        Ok(g) => g,
        Err(e) => panic!("the fixture is refused at line {}: {}", e.line, e.why),
    }
}

/// A tree hash standing for the n-th state of the worktree.
pub fn tree(n: u8) -> [u8; 32] {
    [n; 32]
}

/// The records of a run that ships: core then cli, each green first time.
pub fn shipping(g: &Graph) -> Vec<Record> {
    let p = Project::new(g).unwrap_or_else(|why| panic!("{why}"));
    let mut log = Log::new(p.log.head);
    let mut out = Vec::new();
    let mut put = |task, attempt, e| out.push(log.append(task, attempt, e));
    put(PROJECT, 0, Event::Sealed { root: p.seal_root });
    put(PROJECT, 0, Event::Approved { root: p.seal_root, key: APPROVER });
    for (task, base, done) in [(CORE, tree(1), tree(2)), (CLI, tree(2), tree(3))] {
        let box_hash = p.boxes[usize::from(task)];
        put(task, 0, Event::Ready);
        put(task, 1, Event::Attempt { base, box_hash });
        put(task, 1, Event::Used { tokens: 5000, wall_ms: 20_000 });
        let tested = Event::Tested {
            tree: done,
            sealed_passed: 1,
            sealed_failed: 0,
            added_passed: 2,
            added_failed: 0,
        };
        put(task, 1, tested);
        put(task, 1, Event::Reviewed { diff: [task as u8; 32], verdict: Verdict::Approve });
        put(task, 1, Event::Merged { tree: done });
        put(task, 1, Event::Example { hash: [0xE0 | task as u8; 32] });
    }
    put(PROJECT, 0, Event::Shipped { tree: tree(3), package: [0xAA; 32] });
    out
}

/// The bytes of a log.
pub fn bytes(records: &[Record]) -> Vec<u8> {
    records.iter().flat_map(Record::bytes).collect()
}

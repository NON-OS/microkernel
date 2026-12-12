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

//! A task a planner declares inside the `after` line that orders it is
//! read as that task and its order, with its `writes` and `proves` lines;
//! an `after` line of known tasks, or one with nothing after its second
//! task, is read as before.

use agent_forge::forge::compose;
use agent_graph::parse;

use crate::project::{config, PROMPT};

const SEALED: &str = "tests/sealed/test_calc_rpc.py";

/// The answer of the planner in benchmark project 47-calc-rpc, word for word.
const CALC: &str = "task server the RPC server\nwrites server src/calcrpc/server.py\n\
proves server tests/sealed/test_calc_rpc.py\nafter server client the RPC client\n\
writes client src/calcrpc/client.py\nproves client tests/sealed/test_calc_rpc.py\n";

fn graph(answer: &str) -> agent_graph::Graph {
    let seals = vec![(SEALED.to_string(), "def test(): pass\n".to_string())];
    let text = compose("calcrpc", PROMPT, &seals, answer, &config(false));
    parse(text.as_bytes()).unwrap_or_else(|e| panic!("{}: {}\n{text}", e.line, e.why))
}

#[test]
fn a_task_declared_in_its_after_line_is_that_task_after_the_first() {
    let g = graph(CALC);
    let ids: Vec<&[u8]> = g.tasks.iter().map(|t| t.id.as_slice()).collect();
    assert_eq!(ids, [b"client".as_slice(), b"server"], "in id order");
    let client = &g.tasks[0];
    assert_eq!(client.title, b"the RPC client");
    assert_eq!(client.after, [1], "after the server");
    assert_eq!(client.writes, [b"src/calcrpc/client.py".to_vec()]);
    assert_eq!(client.proves, [0]);
    assert!(g.tasks[1].after.is_empty());
}

#[test]
fn an_after_line_of_known_tasks_or_with_no_title_is_read_as_before() {
    let known = "task a first\nwrites a src/a.py\ntask b second\nwrites b src/b.py\n\
        proves b tests/sealed/test_calc_rpc.py\nafter b a\n";
    let g = graph(known);
    assert_eq!(g.tasks.len(), 2);
    assert_eq!(g.tasks[1].after, [0]);
    let bare =
        "task a first\nwrites a src/a.py\nproves a tests/sealed/test_calc_rpc.py\nafter a z\n";
    let g = graph(bare);
    assert_eq!(g.tasks.len(), 1, "no task is made of a name alone");
    assert!(g.tasks[0].after.is_empty());
    let both = format!("{known}after a b the b again\n");
    assert_eq!(graph(&both).tasks.len(), 2, "a known task is not declared again");
    let stray = format!("{bare}after zz yy a task of no known one\n");
    assert_eq!(graph(&stray).tasks.len(), 1, "an order of no known task makes none");
}

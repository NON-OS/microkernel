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
//! Nothing runs before the sealed tests are approved, and an attempt
//! The cycle rule of the graph reader, checked on every graph of up to four tasks
//! and every set of `after` lines between them (65,536 of them at four), against
//! a plain search for a cycle: a graph is refused for a cycle, or a task
//! waiting for itself, exactly when it has one. The order of Kahn is a graph algorithm this tree has no Lean proof of;
//! this exhaustive test is its evidence, and every `after` naming no task
//! is refused besides.

use agent_graph::hash::{file, hex};
use agent_graph::parse;

const CYCLE: &str = "the after lines make a cycle";
const SELF: &str = "a task does not wait for itself";

fn h(b: &[u8]) -> String {
    String::from_utf8_lossy(&hex(&file(b))).into_owned()
}

/// A graph of `n` tasks, t0..tn, each proving its own sealed test, with an
/// `after` line `ti tj` for every bit `i * n + j` of `edges`.
fn text(n: usize, edges: u32) -> String {
    let mut out = format!("nonos-taskgraph 1\nproject p\nprompt {}\n", h(b"p"));
    (0..n)
        .for_each(|i| out.push_str(&format!("seal tests/sealed/test_{i}.sh {}\n", h(&[i as u8]))));
    for r in ["planner", "coder", "tester", "reviewer"] {
        out.push_str(&format!("role {r} m\n"));
    }
    out.push_str("budget nox 0\nbudget tokens 100\nbudget wall 100\nbudget attempts 100\n");
    for i in 0..n {
        out.push_str(&format!(
            "task t{i} task {i}\nwrites t{i} src/t{i}\nproves t{i} tests/sealed/test_{i}.sh\n"
        ));
        for u in ["nox 0", "tokens 1", "wall 1", "attempts 1"] {
            out.push_str(&format!("limit t{i} {u}\n"));
        }
    }
    for i in 0..n {
        for j in 0..n {
            if edges >> (i * n + j) & 1 == 1 {
                out.push_str(&format!("after t{i} t{j}\n"));
            }
        }
    }
    out
}

/// Whether the `after` edges have a cycle, by trying every path.
fn has_cycle(n: usize, edges: u32) -> bool {
    fn reach(n: usize, edges: u32, from: usize, to: usize, seen: u32) -> bool {
        (0..n).any(|k| {
            edges >> (from * n + k) & 1 == 1
                && (k == to || (seen >> k & 1 == 0 && reach(n, edges, k, to, seen | 1 << k)))
        })
    }
    (0..n).any(|v| reach(n, edges, v, v, 1 << v))
}

#[test]
fn a_graph_is_refused_for_a_cycle_exactly_when_it_has_one() {
    let mut checked = 0u32;
    for n in 1..=4usize {
        for edges in 0..1u32 << (n * n) {
            let got = parse(text(n, edges).as_bytes());
            let refused_for_cycle = got.as_ref().is_err_and(|e| e.why == CYCLE || e.why == SELF);
            assert_eq!(
                refused_for_cycle,
                has_cycle(n, edges),
                "n {n} edges {edges:b}: {:?}",
                got.err()
            );
            if !has_cycle(n, edges) {
                assert!(got.is_ok(), "n {n} edges {edges:b}");
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 2 + 16 + 512 + 65_536);
}

#[test]
fn an_after_line_naming_no_task_is_refused() {
    let t = text(2, 0) + "after t0 t9\n";
    let e = parse(t.as_bytes()).err().map(|e| e.why);
    assert_eq!(e, Some("the line names a task the file does not define"));
}

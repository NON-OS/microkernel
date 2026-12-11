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

//! What a good file means, that its meaning does not depend on its order or
//! comments, and the bounds of the reader.

use agent_graph::encode::graph_hash;
use agent_graph::{parse, Role, Unit};

use crate::fixture::{graph, text};

fn why(file: &str) -> &'static str {
    parse(file.as_bytes()).err().map_or("accepted", |e| e.why)
}

#[test]
fn the_fixture_means_what_it_says() {
    let g = graph();
    assert_eq!(g.project, b"adder");
    assert_eq!(g.model(Role::Coder), b"qwen2.5-coder-7b");
    assert_eq!(g.budget.get(Unit::Nox), 100);
    let ids: Vec<&[u8]> = g.tasks.iter().map(|t| t.id.as_slice()).collect();
    assert_eq!(ids, [&b"cli"[..], b"core"]);
    let cli = &g.tasks[0];
    assert_eq!(cli.title, b"the command line around it");
    assert_eq!(cli.after, [1]);
    assert_eq!(cli.writes, [b"src/cli".to_vec(), b"tests/cli".to_vec()]);
    assert_eq!(cli.proves, [1]);
    assert_eq!(g.seals[0].path, b"tests/sealed/test_add.py");
    assert_eq!(g.task_index(b"core"), Some(1));
    assert_eq!(g.seal_index(b"tests/sealed/test_cli.py"), Some(1));
}

#[test]
fn order_and_comments_do_not_change_the_hash() {
    let t = text();
    let mut lines: Vec<&str> = t.lines().collect();
    let head = lines.remove(0);
    lines.reverse();
    let shuffled = format!("{head}\n\n# reordered\n{}\n", lines.join("\n# between\n"));
    let a = graph();
    let b = parse(shuffled.as_bytes()).unwrap_or_else(|e| panic!("{}: {}", e.line, e.why));
    assert_eq!(a, b);
    assert_eq!(graph_hash(&a), graph_hash(&b));
}

#[test]
fn every_meaning_changes_the_hash() {
    let base = graph_hash(&graph());
    let changes = [
        ("project adder", "project adder2"),
        ("budget nox 100", "budget nox 101"),
        ("the add function", "the add functions"),
        ("writes cli tests/cli", "writes cli tests/clj"),
        ("role tester qwen3-4b", "role tester qwen3-8b"),
        ("limit core attempts 3", "limit core attempts 2"),
    ];
    for (from, to) in changes {
        let g = parse(text().replacen(from, to, 1).as_bytes())
            .unwrap_or_else(|e| panic!("{to}: {}", e.why));
        assert_ne!(graph_hash(&g), base, "{to}");
    }
}

#[test]
fn the_bounds_hold() {
    let t = text();
    let nine: String = (0..9).map(|i| format!("writes core src/w{i}\n")).collect();
    assert_eq!(
        why(&t.replacen("writes core src/adder\n", &nine, 1)),
        "a task writes at most 8 folders"
    );
    let long = format!("writes core src/{}\n", "a".repeat(197));
    assert_eq!(why(&t.replacen("writes core src/adder\n", &long, 1)), "a path is 1 to 200 bytes");
    let title = format!("task core {}\n", "t".repeat(121));
    assert_eq!(
        why(&t.replacen("task core the add function\n", &title, 1)),
        "a title is 1 to 120 bytes"
    );
    let id = "c".repeat(33);
    assert_eq!(
        why(&t.replacen("task core ", &format!("task {id} "), 1)),
        "a task id is 1 to 32 of a-z, 0-9 and -"
    );
    let name = "p".repeat(65);
    assert_eq!(
        why(&t.replacen("project adder", &format!("project {name}"), 1)),
        "a project name is 1 to 64 of a-z, 0-9 and -"
    );
    let seals: String = (0..255).map(|i| format!("seal s/{i} {}\n", "0".repeat(64))).collect();
    assert_eq!(why(&format!("{t}{seals}")), "a graph has at most 256 sealed tests");
    let tasks: String = (0..511).map(|i| format!("task t{i} x\n")).collect();
    assert_eq!(why(&format!("{t}{tasks}")), "a graph has at most 512 tasks");
}

#[test]
fn a_box_word_too_long_is_refused_at_its_task() {
    let wide: String = (0..8).map(|i| format!("writes core src/{i}{}\n", "f".repeat(30))).collect();
    let file = text().replacen("writes core src/adder\n", &wide, 1);
    let e = parse(file.as_bytes()).err().unwrap_or_else(|| panic!("accepted"));
    assert_eq!(e.line, file.lines().position(|l| l.starts_with("task core")).map_or(0, |i| i + 1));
    assert!(e.why.contains("255 bytes"), "{}", e.why);
}

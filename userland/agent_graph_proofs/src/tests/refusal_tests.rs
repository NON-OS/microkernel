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

//! Every refusal of the reader, each by the smallest change to a good file,
//! with the line it names.

use agent_graph::parse;

use crate::fixture::text;

fn refused(file: &str) -> (usize, &'static str) {
    match parse(file.as_bytes()) {
        Ok(_) => panic!("accepted:\n{file}"),
        Err(e) => (e.line, e.why),
    }
}

fn swap(from: &str, to: &str) -> String {
    let t = text();
    assert!(t.contains(from), "the fixture has no {from:?}");
    t.replacen(from, to, 1)
}

/// The last line that starts with `needle`, or is it when it ends a line.
fn line_of(file: &str, needle: &str) -> usize {
    let hit = |l: &str| match needle.strip_suffix('\n') {
        Some(whole) => l == whole,
        None => l.starts_with(needle),
    };
    file.split('\n').enumerate().filter(|(_, l)| hit(l)).last().map_or(0, |(i, _)| i + 1)
}

/// The cases of refusals.txt: the change, the start of the line refused and
/// the reason.
fn cases() -> Vec<[String; 4]> {
    let unescape = |f: &str| f.replace("\\n", "\n").replace("\\t", "\t").replace("\\r", "\r");
    include_str!("refusals.txt")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let f: Vec<String> = l.split(" | ").map(unescape).collect();
            assert_eq!(f.len(), 4, "{l}");
            [f[0].clone(), f[1].clone(), f[2].clone(), f[3].clone()]
        })
        .collect()
}

#[test]
fn each_refusal_names_its_line() {
    let cases = cases();
    assert!(cases.len() >= 45);
    for [from, to, at, why] in &cases {
        let file = swap(from, to);
        let want = if at.is_empty() { 0 } else { line_of(&file, at) };
        assert_eq!(refused(&file), (want, why.as_str()), "{from:?} -> {to:?}");
    }
}

#[test]
fn a_file_too_long_is_refused_whole() {
    let file = format!("{}{}", text(), "#\n".repeat(40000));
    assert_eq!(refused(&file), (0, "a graph file is at most 65536 bytes"));
}

#[test]
fn what_a_file_lacks_is_line_zero() {
    assert_eq!(refused(""), (0, "the file has no nonos-taskgraph 1 line"));
    assert_eq!(refused("# only a comment\n"), (0, "the file has no nonos-taskgraph 1 line"));
    let no_tasks: String = text().lines().take(14).map(|l| format!("{l}\n")).collect();
    assert_eq!(refused(&no_tasks), (0, "a graph has at least one task"));
    let no_seals = text()
        .lines()
        .filter(|l| !l.starts_with("seal ") && !l.starts_with("proves "))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(refused(&no_seals), (0, "a graph seals at least one test"));
}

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

//! The output of a failed test without the frames of the runtime that
//! ran it and without the time it took. A JavaScript failure ends in a
//! stack whose frames inside the runtime say nothing of the code under
//! test; they cost a small model tokens on every retry and push the
//! assertion out of what is kept. The times a runner prints differ from
//! one run to the next: told to a model they make the same failure two
//! questions, so a run asked again does not repeat its answers; so does
//! the address of an object Python prints, as a local of a function. A
//! local of the failed test too long to keep whole is cut in its middle.

/// The output with each stack frame inside the runtime of Node and each
/// time a runner printed taken out.
pub fn quiet(output: &str) -> String {
    let inside = |l: &str| {
        let frame = l.trim_start_matches(['#', ' ']);
        (frame.starts_with("at ") && frame.contains("node:internal/"))
            || frame.starts_with("duration_ms")
    };
    output
        .lines()
        .filter(|l| !inside(l))
        .map(|l| format!("{}\n", short(placeless(timeless(l)))))
        .collect()
}

/// `line` with the address of each object Python names, as `<function f
/// at 0x7f3a2c41e520>`, written `0x?`.
fn placeless(line: String) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line.as_str();
    while let Some(i) = rest.find(" at 0x") {
        let (head, tail) = rest.split_at(i + 6);
        let hex = tail.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(tail.len());
        out.push_str(head);
        out.push_str(if hex >= 4 && tail[hex..].starts_with('>') { "?" } else { &tail[..hex] });
        rest = &tail[hex..];
    }
    out.push_str(rest);
    out
}

/// The length past which a line of the locals pytest prints (`-l`) is cut.
const LONG: usize = 1500;

/// A line `name = value` of the locals of a failed test, cut to its first
/// 300 and last 1000 bytes when longer than LONG: the locals come after
/// the failed assertion, and one holding a large value, as the output of a
/// program, would push the assertion out of the end that is kept. A
/// program the test ran writes its error last, so the end is kept longer.
fn short(line: String) -> String {
    let local = line.split_once(" = ").is_some_and(|(name, _)| {
        let name = name.trim_end();
        !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
    });
    if !local || line.len() <= LONG {
        return line;
    }
    let mut head = 300;
    while !line.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = line.len() - 1000;
    while !line.is_char_boundary(tail) {
        tail += 1;
    }
    format!("{} ... {}", &line[..head], &line[tail..])
}

/// Whether `word` is a time as runners print it: `0.02s`, `12ms`, and
/// the same in brackets, as `(0.00s)` or `(0:01:01)`.
fn time(word: &str) -> bool {
    let w = word.trim_matches(['(', ')', ',', ';']);
    let n = w.strip_suffix("ms").or_else(|| w.strip_suffix('s'));
    let clock = word.starts_with('(') && w.split(':').all(|p| p.parse::<u32>().is_ok());
    n.is_some_and(|n| !n.is_empty() && n.parse::<f64>().is_ok()) || clock && w.contains(':')
}

/// A line of the summaries pytest, unittest, cargo and go print, without
/// the times in it, and the `in` or `finished in` before a time. Any other
/// line is kept as it is, so a time an assertion names is never touched.
fn timeless(line: &str) -> String {
    let t = line.trim();
    let summary = (t.starts_with('=') && t.ends_with('='))
        || t.starts_with("Ran ")
        || t.starts_with("test result:")
        || t.starts_with("--- FAIL:")
        || t.starts_with("--- PASS:")
        || t.starts_with("ok \t")
        || t.starts_with("FAIL\t");
    if !summary || !line.split_whitespace().any(time) {
        return line.to_string();
    }
    let mut kept: Vec<&str> = Vec::new();
    for word in line.split_whitespace() {
        if time(word) {
            while kept.last().is_some_and(|w| matches!(*w, "in" | "finished" | "; finished")) {
                kept.pop();
            }
            continue;
        }
        kept.push(word);
    }
    let end = kept.last().map(|w| w.trim_end_matches(';')).unwrap_or_default();
    let n = kept.len();
    if n > 0 {
        kept[n - 1] = end;
    }
    kept.join(" ")
}

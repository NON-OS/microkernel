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

//! A part of the wipe that was skipped always says so, at once and by name,
//! never stops the parts after it, and never lets the wipe be called whole.

use super::last_words::Wiped;
use super::machine::{run, Rig};
use super::wipe_order::PARTS;

const SAID: [(&str, &str); 12] = [
    ("devices", "[ZS] devices not all stopped: a table's lock was held"),
    ("volume key", "[ZS] volume key not wiped: its lock was held"),
    ("key vault", "[ZS] key vault held: its keys go with the heap, not before"),
    ("dma", "[ZS] DMA frames not all wiped: a table's lock was held"),
    ("frame", "[ZS] boot framebuffer not wiped: its driver holds it"),
    ("spaces", "[ZS] user frames not scrubbed: the paging lock is held"),
    ("ranges", "[ZS] process ranges not wiped: held, or a cpu runs"),
    ("stacks", "[ZS] kernel stacks not wiped: held, or a cpu runs"),
    ("names", "[ZS] host name not wiped: its lock was held"),
    ("log", "[ZS] kernel log not wiped: its lock was held"),
    ("tail", "[ZS] serial tail not wiped: its lock was held"),
    ("heap", "[ZS] heap not wiped whole: a byte read back set"),
];

#[test]
fn each_part_that_fails_is_said_and_the_rest_still_run() {
    // The one part more is the framebuffer's second line, below.
    assert_eq!(SAID.len() + 1, PARTS, "a part of the wipe no test fails");
    let good = run(Rig::default()).steps;
    for (part, line) in SAID {
        let out = run(Rig { halts_after: 0, fails: Some(part) });
        let mut want = good.clone();
        let at = want.iter().position(|s| s == part).expect(part);
        want.insert(at + 1, line.to_string());
        assert_eq!(out.steps, want, "{part}");
        assert_eq!(out.wiped, Wiped::Partly, "{part}");
    }
}

#[test]
fn a_cpu_still_running_is_said_for_each_part_it_costs() {
    let out = run(Rig { halts_after: 9, fails: None });
    let lines: Vec<&str> = out.steps.iter().map(String::as_str).collect();
    let between = |a: &str, b: &str| {
        let at = |s: &str| lines.iter().position(|l| *l == s).unwrap_or_else(|| panic!("{s}"));
        lines[at(a) + 1..at(b)].to_vec()
    };
    let redraw = "[ZS] boot framebuffer may be drawn again: a cpu did not halt";
    assert_eq!(between("frame", "spaces, tried"), [redraw]);
    assert_eq!(between("spaces, tried", "names"), [SAID[6].1, SAID[7].1]);
}

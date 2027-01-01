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

use super::rule::{ended_with, holder, stdin_ended, Run, UNFED_STDIN_MS};

fn run(name: &'static str, pid: u32, parent: u32, started_ms: u64, fed: bool) -> Run {
    Run { name, pid, parent, started_ms, by_person: false, fed }
}

/// The squat the finding describes: a run nobody feeds held its slot for
/// ever. Its stdin now ends at the bound, and not a millisecond before.
#[test]
fn an_unfed_stdin_ends_at_the_bound_and_not_before() {
    let r = run("tool.tokei", 40, 30, 1_000, false);
    for t in [0, 1_000, 1_000 + UNFED_STDIN_MS - 1] {
        assert!(!stdin_ended(&r, t), "ended early at {t}");
    }
    for t in [1_000 + UNFED_STDIN_MS, u64::MAX] {
        assert!(stdin_ended(&r, t), "still open at {t}");
    }
}

/// A run its parent has fed is that of the person, however long they take to type.
#[test]
fn a_fed_stdin_never_ends_by_the_clock() {
    for (start, now) in [(0, 0), (0, UNFED_STDIN_MS), (5, u64::MAX), (u64::MAX, 0)] {
        assert!(!stdin_ended(&run("tool.rg", 41, 30, start, true), now));
    }
}

/// The agent of the Terminal plans for a minute, then asks for a yes.
#[test]
fn a_run_of_the_person_waits_for_them_however_late_it_asks() {
    for now in [0, UNFED_STDIN_MS, 10 * UNFED_STDIN_MS, u64::MAX] {
        let asked = Run { by_person: true, ..run("tool.agent", 40, 30, 0, false) };
        assert!(!stdin_ended(&asked, now));
    }
}

#[test]
fn every_run_of_a_parent_ends_with_it_and_no_other() {
    let runs = [
        run("tool.tokei", 40, 30, 0, false),
        run("tool.rg", 41, 31, 0, true),
        run("tool.fd", 42, 30, 0, true),
    ];
    assert_eq!(ended_with(&runs, 30), vec![40, 42]);
    assert_eq!(ended_with(&runs, 31), vec![41]);
    assert!(ended_with(&runs, 99).is_empty());
}

#[test]
fn a_refused_run_finds_the_holder_by_its_exact_name() {
    let runs = [run("tool.tokei", 40, 30, 0, false), run("tool.rg", 41, 31, 0, true)];
    assert_eq!(holder(&runs, b"tool.rg").map(|r| (r.pid, r.parent)), Some((41, 31)));
    assert!(holder(&runs, b"tool.r").is_none());
    assert!(holder(&runs, b"tool.rgx").is_none());
}

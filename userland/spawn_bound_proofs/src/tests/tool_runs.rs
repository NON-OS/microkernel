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

//! The runs of the boot self-test (ADR 0006, the probe page), run on the
//! stand-in host of tool_runs_host.rs.

use super::tool_runs_host::StandIn;
use crate::tool_runs::{run_all, runs};

fn labels(cc_test: bool) -> Vec<&'static str> {
    runs(cc_test).map(|run| run.2).collect()
}

#[test]
fn the_two_mark_runs_are_in_an_image_with_cc_test_only() {
    let tools =
        ["grex", "tokei", "csview", "pastel", "jsonxf", "huniq", "dotenv-linter", "rg", "sd"];
    assert_eq!(labels(false), tools);
    assert_eq!(labels(true)[..9], tools);
    assert_eq!(labels(true)[9..], ["cc-test mark form", "cc-test mark sign"]);
    let marks: Vec<_> = runs(true).skip(9).map(|run| (run.0, run.1)).collect();
    let form: (&[u8], &[u8]) = (b"tool.cc-test", b"cc-test\0mark\0form");
    let sign: (&[u8], &[u8]) = (b"tool.cc-test", b"cc-test\0mark\0sign");
    assert_eq!(marks, [form, sign]);
}

#[test]
fn each_run_is_waited_on_by_its_own_pid_before_the_next_starts() {
    let host = StandIn::new(2, b"");
    run_all(true, &host);
    let log = host.log.borrow();
    let mut want = Vec::new();
    for (i, (service, argv, label)) in runs(true).enumerate() {
        let pid = 10 + i;
        want.push(format!("TOOL-SELFTEST run: {label}"));
        want.push(format!(
            "spawn {} {}",
            String::from_utf8_lossy(service),
            String::from_utf8_lossy(argv)
        ));
        want.extend([
            format!("alive {pid}"),
            "yield".into(),
            format!("alive {pid}"),
            "yield".into(),
        ]);
        want.push(format!("alive {pid}"));
        want.push(format!("TOOL-SELFTEST done: {label}"));
    }
    assert_eq!(*log, want);
}

#[test]
fn a_refused_start_is_told_and_not_waited_on() {
    let host = StandIn::new(0, b"tool.cc-test");
    run_all(true, &host);
    let log = host.log.borrow();
    let at = log.iter().position(|line| line == "spawn tool.cc-test cc-test\0mark\0form").unwrap();
    let want = [
        "error: tool self-test spawn failed",
        "TOOL-SELFTEST done: cc-test mark form",
        "TOOL-SELFTEST run: cc-test mark sign",
    ];
    assert_eq!(log[at + 1..at + 4], want);
    assert_eq!(log.iter().filter(|line| line.starts_with("error")).count(), 2);
}

#[test]
fn a_run_that_never_ends_is_told_and_the_next_still_runs() {
    let host = StandIn::new(u32::MAX, b"");
    run_all(false, &host);
    let log = host.log.borrow();
    assert_eq!(
        log.iter().filter(|line| *line == "error: TOOL-SELFTEST run did not end").count(),
        9
    );
    assert_eq!(log.iter().filter(|line| line.starts_with("TOOL-SELFTEST done")).count(), 9);
    assert_eq!(log.iter().filter(|line| *line == "yield").count(), 9 * 64_000);
}

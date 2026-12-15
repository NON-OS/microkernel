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
//! A report is told without the times its runner printed: they differ from
//! one run to the next, and a model told a different time is asked another
//! question, so a run asked again would not repeat its answers. A time an
//! assertion names is kept, and a pytest run that came close is still
//! read as close without its time.

use agent_forge::agents::close;
use agent_forge::check::quiet;

#[test]
fn the_times_of_a_runner_are_not_told() {
    for (said, told) in [
        ("===== 1 failed, 1 passed in 0.05s =====", "===== 1 failed, 1 passed ====="),
        ("=== 2 failed, 9 passed in 61.20s (0:01:01) ===", "=== 2 failed, 9 passed ==="),
        ("Ran 4 tests in 0.001s", "Ran 4 tests"),
        (
            "test result: FAILED. 3 passed; 1 failed; finished in 0.12s",
            "test result: FAILED. 3 passed; 1 failed",
        ),
        ("--- FAIL: TestAdd (0.00s)", "--- FAIL: TestAdd"),
        ("FAIL\tadd\t0.004s", "FAIL add"),
    ] {
        assert_eq!(quiet(said), format!("{told}\n"), "{said}");
    }
    let node = "not ok 1 - adds\n  ---\n  duration_ms: 1.25\n  ...\n# duration_ms 40.1\n";
    assert_eq!(quiet(node), "not ok 1 - adds\n  ---\n  ...\n");
    // Two runs of one failure, timed apart, are one report.
    let run = |t: &str| quiet(&format!("E  assert 2 == 3\n===== 1 failed in {t} =====\n"));
    assert_eq!(run("0.03s"), run("0.05s"));
}

#[test]
fn a_time_an_assertion_names_is_kept() {
    for kept in [
        "E  assert fmt(65) == '1m 5s'",
        "E  AssertionError: timed out in 5s",
        "    sleep(0.5s)",
        "ok 1 - waits 2s",
    ] {
        assert_eq!(quiet(kept), format!("{kept}\n"));
    }
}

#[test]
fn a_close_pytest_run_is_close_without_its_time() {
    let told = |end: &str| {
        format!("It wrote:\nFILE: a.py\n```\nx\n```\n\nThe tests failed:\nFAILED t.py\n{end}")
    };
    let end = quiet("===== 1 failed, 3 passed in 0.02s =====\n");
    assert!(close(&told(&end)), "{end}");
    assert!(!close(&told(&quiet("===== 1 failed, 2 passed in 0.02s =====\n"))));
    assert!(!close(&told("1 failed, 3 passed\n")), "a line not wrapped as pytest ends a run");
}

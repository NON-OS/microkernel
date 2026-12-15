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

//! A loop of tries that sleeps after its last try too is named when the
//! test got one more item than it wanted; a loop that tests its variable
//! before it sleeps, a loop with no sleep in it, a report with no extra
//! item, a test file and a file that is no Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 49-health-retry wrote in attempt six of a run, cut down.
const RETRY: &str = "def check_health(base_url, retries=0, delay=0.0):\n    \
    for _ in range(retries + 1):\n        status = probe(base_url)\n\n        \
    if status == 200:\n            return True\n        \
    if status is None or status == 503:\n            time.sleep(delay)\n        \
    else:\n            return False\n    return False\n";

/// The end of what the test said.
const MORE: &str = "E       assert [1.5, 1.5, 1.5] == [1.5, 1.5]\nE         \nE         \
                    Left contains one more item: 1.5\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn a_loop_that_sleeps_after_its_last_try_is_named() {
    let said = told(RETRY, "src/healthcheck/client.py", MORE);
    let want = "In src/healthcheck/client.py, line 2, the loop `for _ in range(retries + 1):` \
                sleeps at line 8, `time.sleep(delay)`, after every failed try, the last one too";
    assert!(said.contains(want), "{said}");
    let one = MORE.replace("one more item", "1 more item");
    assert!(told(RETRY, "s.py", &one).contains("sleeps at line 8"), "the older pytest");
    // A variable used, but never tested, and one letter long.
    let named =
        RETRY.replace("for _ in", "for i in").replace("probe(base_url)", "probe(base_url, i)");
    assert!(told(&named, "s.py", MORE).contains("sleeps at line 8"), "a variable never tested");
}

#[test]
fn a_guarded_loop_or_another_fault_says_nothing() {
    let guarded = RETRY.replace("for _ in", "for attempt in").replace(
        "            time.sleep(delay)\n",
        "            if attempt < retries:\n                time.sleep(delay)\n",
    );
    let after = RETRY
        .replace("            time.sleep(delay)\n", "            pass\n")
        .replace("False\n    return False\n", "False\n    time.sleep(delay)\n    return False\n");
    let looped = RETRY.replace("for _ in range(retries + 1):", "while True:");
    let listed = RETRY.replace("range(retries + 1)", "probes");
    let fewer = MORE.replace("Left contains one more item", "Right contains one more item");
    for (text, path, report) in [
        (guarded.as_str(), "s.py", MORE),
        (after.as_str(), "s.py", MORE),
        (looped.as_str(), "s.py", MORE),
        (listed.as_str(), "s.py", MORE),
        (RETRY, "s.py", fewer.as_str()),
        (RETRY, "tests/test_s.py", MORE),
        (RETRY, "s.txt", MORE),
    ] {
        assert!(!told(text, path, report).contains("the last one too"), "{path} {text} {report}");
    }
}

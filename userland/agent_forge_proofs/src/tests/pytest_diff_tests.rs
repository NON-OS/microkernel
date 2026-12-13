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
//! A failing pytest test is reported with its whole assertion diff, so the
//! next coder reads every value that differed, not the first and a note to
//! run again with -v; one that fails and then hangs in a teardown is
//! reported with its failure and the threads where it hung.

use super::build_tests::tested;

#[test]
fn a_python_failure_shows_the_whole_diff() {
    let text = "def test_list():\n    assert list(range(30)) == list(range(29)) + [99]\n";
    let (o, _) = tested("test_list.py", text);
    assert!(!o.passed, "{}", o.output);
    assert!(!o.output.contains("Use -v to get more diff"), "{}", o.output);
    assert!(o.output.contains("Full diff"), "{}", o.output);
}

#[test]
fn a_failed_test_that_hangs_in_teardown_shows_its_failure_and_where_it_hung() {
    let text = "import threading\nimport pytest\n\n@pytest.fixture\ndef port():\n    yield 1\n    \
                threading.Event().wait()\n\ndef test_left(port):\n    assert 1 + 1 == 3\n";
    let (o, _) = tested("test_hang.py", text);
    assert!(!o.passed, "{}", o.output);
    assert!(o.output.contains("assert (1 + 1) == 3"), "the failure: {}", o.output);
    assert!(o.output.contains("ran past 20 seconds"), "{}", o.output);
    assert!(o.output.contains("test_hang.py\", line 7 in port"), "where: {}", o.output);
    assert!(o.ms < 60_000, "it ends at the bound, not when the box runs out of time: {}", o.ms);
}

#[test]
fn a_teardown_that_ends_in_time_bounds_nothing_after_it() {
    let text = "import time\nimport pytest\n\n@pytest.fixture\ndef port():\n    yield 1\n\n\
                def test_first(port):\n    pass\n\ndef test_long():\n    time.sleep(22)\n";
    let (o, _) = tested("test_long.py", text);
    assert!(o.passed && !o.output.contains("ran past"), "{}", o.output);
}

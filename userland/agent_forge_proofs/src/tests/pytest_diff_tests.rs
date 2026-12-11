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
//! run again with -v.

use super::build_tests::tested;

#[test]
fn a_python_failure_shows_the_whole_diff() {
    let text = "def test_list():\n    assert list(range(30)) == list(range(29)) + [99]\n";
    let (o, _) = tested("test_list.py", text);
    assert!(!o.passed, "{}", o.output);
    assert!(!o.output.contains("Use -v to get more diff"), "{}", o.output);
    assert!(o.output.contains("Full diff"), "{}", o.output);
}

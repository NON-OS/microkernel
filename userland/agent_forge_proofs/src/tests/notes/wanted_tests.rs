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
//! A line the program printed itself, where the test wanted another
//! string the same line prints, is told that a value it fills in is
//! wrong; where the test wanted no such string, the old note stands.

use agent_forge::forge::printed;
use agent_forge::tree::Change;

/// What 25-csv-sum wrote in attempt six, cut to the lines that matter.
const SUM: &str = "def main():\n    for i, row in enumerate(reader):\n        try:\n            \
    total += float(row[name])\n        except ValueError:\n            \
    print(f\"error: row {i + 1}: bad value '{value}'\", file=sys.stderr)\n";

/// The lines of its report, as pytest wrote them.
const REPORT: &str =
    "E       assert \"error: row 2: bad value 'x7'\" in \"error: row 4: bad value \
    'x7'\\n\"\nE        +  where \"error: row 4: bad value 'x7'\\n\" = CompletedProcess(args=['p', \
    'b'], returncode=1, stdout='', stderr=\"error: row 4: bad value 'x7'\\n\").stderr\n";

fn note(report: &str) -> String {
    let change = Change { path: "src/csvsum.py".into(), before: None, after: Some(SUM.into()) };
    printed(&[change], report)
}

#[test]
fn a_printed_line_the_test_wanted_with_another_value_is_told_so() {
    let said = "The program printed `error: row 4: bad value 'x7'` itself: line 6 of \
                src/csvsum.py, `print(f\"error: row {i + 1}: bad value '{value}'\", \
                file=sys.stderr)`, under `except ValueError:`, where the test wanted `error: \
                row 2: bad value 'x7'`. That line is right to run; a value it fills in is not.";
    assert!(note(REPORT).contains(said), "{}", note(REPORT));
    let equal = REPORT.replacen(" in \"error", " == \"error", 1);
    assert!(note(&equal).contains("where the test wanted"), "an == assertion");
    let single =
        REPORT.replacen("assert \"error: row 2: bad value 'x7'\"", "assert 'error: row 2'", 1);
    assert!(!note(&single).contains("where the test wanted"), "a string the line cannot print");
}

#[test]
fn a_test_that_wanted_no_such_line_keeps_the_old_note() {
    let other = REPORT.replacen("row 2: bad value", "missing column", 1);
    let same = REPORT.replacen("row 2: bad", "row 4: bad", 1);
    let after = REPORT.replacen("'x7'\" in", "'x7'\" not in", 1);
    for report in [other, same, after] {
        let note = note(&report);
        assert!(note.contains("Find why it ran for them"), "{report}{note}");
        assert!(!note.contains("where the test wanted"), "{report}");
    }
}

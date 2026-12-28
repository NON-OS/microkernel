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
//! A failed pytest test is reported with its locals, so a program the test
//! ran and only read the output of is told with the error it wrote; this
//! was benchmark project 25-csv-sum, whose three attempts were told only
//! `assert '' == '6.00\n'`. A local too long to keep whole is cut in its
//! middle, so the assertion above it stays in what is kept.

use agent_forge::check::quiet;

use super::build_tests::tested;

const RAN: &str = "import subprocess, sys\n\ndef test_sum():\n    \
    r = subprocess.run([sys.executable, '-c', 'import csv; csv.reader([], delimiter=\"ab\")'],\n        \
    capture_output=True, text=True)\n    out = r.stdout\n    assert out == '6.00\\n'\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_error_a_program_a_test_ran_wrote_is_reported() {
    let (o, _) = tested("test_sum.py", RAN);
    assert!(!o.passed, "{}", o.output);
    assert!(o.output.contains("TypeError: \"delimiter\" must be a "), "{}", o.output);
    assert!(o.output.contains("r          = CompletedProcess("), "{}", o.output);
}

#[test]
fn a_long_local_is_cut_in_its_middle() {
    let line = format!(
        "r          = CompletedProcess(stdout='{}', stderr='TypeError: x')",
        "a".repeat(3000)
    );
    let told = quiet(&format!("E       assert '' == '6.00'\n{line}\n"));
    assert!(told.starts_with("E       assert '' == '6.00'\n"), "{told}");
    let cut = told.lines().nth(1).unwrap_or_default();
    assert_eq!(cut.len(), 300 + 5 + 1000, "{cut}");
    assert!(
        cut.starts_with("r          = CompletedProcess(")
            && cut.ends_with("stderr='TypeError: x')")
    );
    assert!(cut.contains("a ... a"), "{cut}");
}

#[test]
fn a_short_local_and_a_long_line_that_is_no_local_are_kept_whole() {
    let short = "out        = ''";
    let long = format!("E       AssertionError: {} = 1", "b".repeat(2000));
    let named = format!("x.y = {}", "c".repeat(2000));
    let nameless = format!("     = {}", "d".repeat(2000));
    for line in [short.to_string(), long, named, nameless] {
        assert_eq!(quiet(&line), format!("{line}\n"));
    }
    let wide = format!("r = '{}'", "\u{e9}".repeat(1000));
    let told = quiet(&wide);
    assert_eq!(told.len(), 299 + 5 + 999 + 1, "cut at the char boundary nearest inside");
}

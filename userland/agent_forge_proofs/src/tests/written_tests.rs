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
//! After a repeated failure the coder is shown the failure without the code
//! that failed: every FILE block and removal `written` makes is taken out,
//! the report around it kept whole, and a text without them is unchanged.

use agent_forge::agents::{without_written, written};
use agent_forge::tree::Change;

fn change(path: &str, after: Option<&str>) -> Change {
    Change { path: path.into(), before: None, after: after.map(|a| a.as_bytes().to_vec()) }
}

#[test]
fn the_code_goes_and_the_failure_stays() {
    let code = "def decode(s):\n    return s\n";
    let wrote = written(&[change("src/rle.py", Some(code)), change("src/old.py", None)]);
    let report = "\nThe tests failed:\nE   ValueError: malformed\n1 failed\n";
    let told = format!("Note before.\n{wrote}{report}");
    let shown = without_written(&told);
    assert_eq!(shown, format!("Note before.\n{report}"));
    assert!(!shown.contains("def decode") && !shown.contains("src/old.py"));
}

#[test]
fn a_text_without_files_is_kept() {
    let told = "The tests failed:\nE   AssertionError\n";
    assert_eq!(without_written(told), told);
    let empty = written(&[]);
    assert_eq!(without_written(&format!("{empty}tail\n")), "tail\n");
}

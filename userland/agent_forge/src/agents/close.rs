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

//! Whether a failed attempt came close: its report names checks that
//! passed, at least three, and one or two that failed. A small model asked
//! to write such a file again whole tends to lose a part that was right
//! while it mends the part that was wrong, so the coder of a close attempt
//! is asked for an edit of the file it is shown, not for the file.

/// The line that opens the test report in what a red attempt is told.
pub const TESTS_FAILED: &str = "\nThe tests failed:\n";

/// What a coder is asked for after a failed attempt that was not close.
pub const WHOLE: &str = "The worktree is back where that attempt started, so nothing it wrote \
is kept. Fix it: answer with every file the task needs, in full, the ones that were right as well.";

/// What a coder is asked for after a close one.
pub const MEND: &str = "The worktree is back where that attempt started, but most of the \
checks pass, so do not write the file again. Answer with an EDIT of each file shown above under \
\"It wrote\": change only the lines the failed check needs, each SEARCH copied exactly from the \
file as shown. The edit is applied to the file as it is shown.";

/// Whether the report in `failure` names at least three checks that
/// passed (`ok ...`) and one or two that failed (`FAIL - ...`, a shell
/// suite; `not ok ...`, TAP).
pub fn close(failure: &str) -> bool {
    let Some((_, report)) = failure.split_once(TESTS_FAILED) else { return false };
    let count = |opens: &[&str]| {
        let named = |l: &&str| opens.iter().any(|o| l.starts_with(o));
        report.lines().map(str::trim_start).filter(named).count()
    };
    (1..=2).contains(&count(&["FAIL - ", "not ok "])) && count(&["ok "]) >= 3
}

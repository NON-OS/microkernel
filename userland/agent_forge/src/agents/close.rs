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
//! passed, at least three, and one or two that failed, line by line or
//! in the counts a pytest run ends with. A small model asked
//! to write such a file again whole tends to lose a part that was right
//! while it mends the part that was wrong, so the coder of a close attempt
//! is asked for an edit of the file it is shown, not for the file.

use super::written::{without_written, HEAD};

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

/// What a coder that made a change the task already failed with is told,
/// with what the failed attempt itself was told (`before`). After a change
/// that came close the failure is passed on with its code, so the next
/// attempt is asked for an edit of it: written again from the start, the
/// server of benchmark 41-kv-store that passed four of six tests passed
/// none. Else the coder is asked to try another way, its code left out.
pub fn repeated(before: Option<&str>) -> String {
    let said = "You made the same change as an attempt that failed.";
    let Some(before) = before else { return format!("{said} {AFRESH}") };
    match close(before) {
        true => format!("{said} {KEEP}\n\nThat attempt failed so:\n{before}"),
        false => format!("{said} {AFRESH}\n\nThat attempt failed so:\n{}", without_written(before)),
    }
}

const AFRESH: &str = "Try another way: write the files again from the start, not from the \
code that failed.";

const KEEP: &str = "It passed most of the checks: keep the code that passes them and change \
only what the failed check needs.";

/// What a second attempt in a row that changed nothing is told. It asks
/// for the whole file, so the coder is then not asked for an edit as well.
pub const AGAIN: &str = "\nTwice now an answer changed nothing. Write each file the failure \
                         is in again with FILE:, in full, changed where the failure shows.";

/// Whether the coder told `failure` is asked for an edit of what it was
/// shown (MEND) rather than for its files whole. A failure that shows no
/// files, as after a repeated change, has nothing to edit.
pub fn mends(failure: &str) -> bool {
    close(failure) && !failure.contains(AGAIN) && failure.contains(HEAD)
}

/// Whether the report in `failure` names at least three checks that
/// passed and one or two that failed: `ok ...` and `FAIL - ...` lines (a
/// shell suite), `not ok ...` lines (TAP), or the counts a pytest run
/// ends with.
pub fn close(failure: &str) -> bool {
    let Some((_, report)) = failure.split_once(TESTS_FAILED) else { return false };
    let count = |opens: &[&str]| {
        let named = |l: &&str| opens.iter().any(|o| l.starts_with(o));
        report.lines().map(str::trim_start).filter(named).count()
    };
    let ends = report.lines().filter_map(counts);
    let (failed, passed) = ends.fold((0, 0), |(f, p), (failed, passed)| (f + failed, p + passed));
    (1..=2).contains(&(count(&["FAIL - ", "not ok "]) + failed)) && count(&["ok "]) + passed >= 3
}

/// The failed and the passed of the line a pytest run ends with, as
/// `== 1 failed, 3 passed in 0.02s ==`. A run with an error in it did not
/// reach its tests, and is never close.
fn counts(line: &str) -> Option<(usize, usize)> {
    let t = line.trim();
    let wrapped = t.starts_with('=') && t.ends_with('=');
    let said = match t.trim_matches(['=', ' ']).rsplit_once(" in ") {
        Some((said, time)) => {
            time.strip_suffix('s')?.parse::<f64>().ok()?;
            said
        }
        // Told without its time (`check::quiet`), the line is known by
        // the rules around it.
        None if wrapped => t.trim_matches(['=', ' ']),
        None => return None,
    };
    let mut out = (0, 0);
    for part in said.split(", ") {
        let (n, what) = part.split_once(' ')?;
        let n: usize = n.parse().ok()?;
        match what {
            "failed" => out.0 += n,
            "passed" => out.1 += n,
            "error" | "errors" => out.0 += 3,
            _ => {}
        }
    }
    Some(out)
}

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

//! The failed attempt of a task that came nearest to passing. A small model
//! told of each failure in turn can drift: one attempt fails a single
//! check, the next rewrites the file and fails five. Each attempt after a
//! failed one is told of the last; when the last failed more tests than an
//! earlier attempt did, the next is told of that earlier one instead, so
//! the task goes on from its nearest attempt and not from its latest. The
//! nearest is kept in the folder of the run, so a resumed run goes on from
//! the same one.

use std::fs;
use std::io;
use std::path::Path;

use crate::agents::TESTS_FAILED;
use crate::check::{unreached, TIMED_OUT, UNPARSED};

/// What the teardown guard of a Python test prints when a teardown hangs
/// (`check/build_script.rs`).
const HUNG: &str = "ran past 20 seconds:";

/// How many tests the report in `told` names as failed: the lines that
/// open with the word FAIL or FAILED (a pytest summary, a shell check),
/// ERROR (a pytest test whose setup failed) or `not ok` (TAP).
/// None when `told` holds no report or its report names no test, when a
/// file it wrote does not parse, and when its tests never reached the code
/// (`unreached`: an import that failed, a file the runner could not load),
/// and when a test ran out of time or hung in its teardown, as the tests
/// after it never ran: its count says nothing of how near it came, and the
/// next attempt needs its own error (benchmark project 44-line-server, a
/// later run: a hung first attempt was told again to five attempts that
/// ended the hang and failed a test past it).
pub fn failures(told: &str) -> Option<usize> {
    if told.contains(UNPARSED) {
        return None;
    }
    let (_, report) = told.split_once(TESTS_FAILED)?;
    if unreached(report) || report.contains(TIMED_OUT) || report.contains(HUNG) {
        return None;
    }
    let opens = ["FAIL ", "FAIL:", "FAILED ", "ERROR ", "not ok "];
    let named = |l: &&str| opens.iter().any(|o| l.starts_with(o));
    let n = report.lines().map(str::trim_start).filter(named).count();
    (n > 0).then_some(n)
}

/// What the attempt after a failed one is told, given `told` of that
/// failed one: `told` itself, kept as the nearest when it failed fewer
/// tests than any before it; else what the nearest was told, under a line
/// that says the last attempt is put aside.
pub fn nearest(dir: &Path, task: u16, told: String) -> io::Result<String> {
    let Some(now) = failures(&told) else { return Ok(told) };
    let path = dir.join("told").join(format!("{task}.near"));
    let kept = fs::read_to_string(&path).ok().and_then(|k| Some((failures(&k)?, k)));
    match kept {
        Some((best, text)) if best < now => Ok(format!(
            "The last attempt failed more tests than an earlier attempt did ({now} \
             against {best}), so the last one is put aside. Go on from the earlier \
             attempt, told here, and change only what its failure needs.\n{text}"
        )),
        Some((best, _)) if best == now => Ok(told),
        _ => {
            let new = path.with_extension("new");
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder)?;
            }
            fs::write(&new, &told)?;
            fs::rename(new, path)?;
            Ok(told)
        }
    }
}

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

//! Whether a red attempt failed with the errors the attempt before was
//! told of, read from the lines of the report that name its errors.

use super::super::stderr::stderr;
use super::spaced::spaced;

/// The lines of a test report that name its errors: pytest `E` lines, the
/// `not ok` lines of a TAP report (node test runner), and any line naming
/// an error or a failed assertion, each with its runs of
/// spaces made one, since pytest indents an error by how deep it was raised.
/// A line that quotes the stderr of a process holding a traceback is named
/// by the error the traceback ends with, since the quoted frames hold the
/// line of code that raised it, which each attempt may write anew. The
/// full diff pytest writes under an assertion is left out: it holds the
/// values of the assertion again, a dict in the order its keys went in, and
/// the same error read as a new one with its keys in another order
/// (benchmark project 32-dijkstra, attempts two to four in a later run).
fn errors(report: &str) -> Vec<String> {
    let mut diff = false;
    report
        .lines()
        .map(str::trim_end)
        .filter(|l| {
            diff = match l.strip_prefix('E').map(str::trim) {
                Some("Full diff:") => true,
                Some(_) => diff,
                None => false,
            };
            !diff
        })
        .filter(|l| {
            l.starts_with("E ")
                || l.contains("Error:")
                || l.contains("Error ")
                || l.contains("FAIL -")
                || l.trim_start().starts_with("not ok ")
        })
        .filter(|l| !l.trim_start_matches('E').trim().is_empty())
        .map(|l| spaced(stderr(l).lines().last().unwrap_or(l)))
        .collect()
}

/// How what an attempt is told opens when its failure is the one the
/// attempt before failed with (`again`, `raiser`): a coder stuck on it is
/// asked of the larger coder (`steps.rs`).
pub const SAME: &str = "This is the same error the attempt before failed with";

/// What to add to the report of a red attempt when its errors are all ones the
/// attempt was already told of: nothing, when any is new or none is named.
pub fn again(told: Option<&str>, report: &str) -> &'static str {
    let found = errors(report);
    let told = told.map(|t| t.lines().map(spaced).collect::<Vec<_>>().join("\n"));
    match told {
        Some(t) if !found.is_empty() && found.iter().all(|e| t.contains(e.as_str())) => {
            "\nThis is the same error the attempt before failed with: that change did not \
             reach its cause. Read the error again and look for its cause somewhere else.\n"
        }
        _ => "",
    }
}

/// How what an attempt is told says that a note it is given was given to
/// the attempt before as well: a coder stuck on it is asked of the larger
/// coder, as one stuck on its error is (`steps.rs`).
pub const RETOLD: &str = "The attempt before was given the note that starts";

/// What to add to the notes of a red attempt when one of them was in what
/// the attempt before was told: its change failed again in another way and
/// left that cause as it was (benchmark projects 41-kv-store and
/// 43-url-shortener, a note on the handler told twice in a row in a run,
/// each time with another error, so the larger coder was never asked).
/// Nothing when no note was told before.
pub fn retold(told: Option<&str>, notes: &str) -> String {
    let Some(told) = told else { return String::new() };
    let Some(line) = notes.lines().map(str::trim).find(|l| !l.is_empty() && told.contains(l))
    else {
        return String::new();
    };
    let start = line.split_once(':').map_or(line, |(s, _)| s);
    format!(
        "\n{RETOLD} `{start}` as well, and its change did not act on it. Do what that note \
         says.\n"
    )
}

/// How what an attempt is told says that an attempt before it was stuck
/// on the task: a coder once stuck stays with the larger coder, as one
/// stuck now is (`steps.rs`).
pub const STILL: &str = "An attempt before this one was stuck on this task as well.";

/// What to add to what a red attempt is told when what the attempt before
/// was told said it was stuck and this does not say so itself (benchmark
/// project 41-kv-store: the larger coder, asked once, fixed the handler
/// and got as far as the DELETE test, and the next attempt, back with the 7B
/// coder, broke the server again). Nothing otherwise.
pub fn still(told: Option<&str>, said: &str) -> String {
    let was = told.is_some_and(|t| [SAME, RETOLD, STILL].iter().any(|m| t.contains(m)));
    match was && ![SAME, RETOLD].iter().any(|m| said.contains(m)) {
        true => format!("\n{STILL}\n"),
        false => String::new(),
    }
}

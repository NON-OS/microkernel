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

//! A failure the coder was already told of. A small model handed the same
//! error twice tends to make the same change a third time; saying that the
//! last change did not reach the cause of the error is all the forge can add
//! without reading the code for it.

use super::absent::{absent, items, keyed};
use super::applied::Applied;
use super::closed::closed;
use super::handler::fresh;
use super::nested::{elsewhere, nested};
use super::port::unread;
use super::posix::bashisms;
use super::printed::printed;
use super::raiser::raiser;
use super::rebound::rebound;
use super::shadow::shadows;
use super::stderr::stderr;
use super::unimported::unimported;
use crate::agents::{written, TESTS_FAILED};
use crate::tree::Change;

/// What the next attempt is told of a red one: what it wrote, the files it
/// wrote outside its folders that were refused, the files that do not
/// parse (`unparsed`), the report, and what the forge can add to it.
pub fn red(
    change: &[Change],
    applied: &Applied,
    unparsed: &str,
    report: &str,
    told: Option<&str>,
) -> String {
    let again = match again(told, report) {
        "" => String::new(),
        said => raiser(change, report).unwrap_or_else(|| said.to_string()),
    };
    let (hidden, bash, kept) = (shadows(change), bashisms(change), rebound(change));
    let (shut, zero, deep) = (closed(change), unread(change), nested(change, report));
    let (lone, gone, anew) = (unimported(change, report), absent(change, report), fresh(change));
    let (said, joined) = (printed(change, report), elsewhere(change, report));
    let (keys, extra) = (keyed(change, report), items(report));
    let (refused, missed) = (applied.outside(), applied.told());
    format!(
        "{}{refused}{missed}{unparsed}{TESTS_FAILED}{report}{again}{hidden}{shut}{zero}{deep}{lone}{gone}{joined}{keys}{extra}{anew}{kept}{said}{bash}",
        written(change)
    )
}

/// The lines of a test report that name its errors: pytest `E` lines, the
/// `not ok` lines of a TAP report (node test runner), and any line naming
/// an error or a failed assertion, each with its runs of
/// spaces made one, since pytest indents an error by how deep it was raised.
/// A line that quotes the stderr of a process holding a traceback is named
/// by the error the traceback ends with, since the quoted frames hold the
/// line of code that raised it, which each attempt may write anew.
fn errors(report: &str) -> Vec<String> {
    report
        .lines()
        .map(str::trim_end)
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

/// `text` with its runs of spaces made one, and the hex digits of each
/// `0x` address (six digits or more) left out: an object printed by its
/// address is at another address on each run, and the error naming it is
/// still the same.
fn spaced(text: &str) -> String {
    let words = text.split_whitespace().map(|w| match w.split_once("0x") {
        Some((head, tail)) if tail.len() - hex(tail).len() >= 6 => {
            format!("{head}0x{}", hex(tail))
        }
        _ => w.to_string(),
    });
    words.collect::<Vec<_>>().join(" ")
}

/// `s` past the hex digits it opens with.
fn hex(s: &str) -> &str {
    s.trim_start_matches(|c: char| c.is_ascii_hexdigit())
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

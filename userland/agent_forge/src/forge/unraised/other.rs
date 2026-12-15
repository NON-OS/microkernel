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

//! A call in a pytest `raises` block that raised another error than the one
//! the block wants. The report then ends with the other error deep in a
//! library, and the coder is not told that the test wanted an error at all
//! (benchmark project 41-kv-store, attempt six of a run: `c.get("missing")`
//! sat in `pytest.raises(KeyError)` and the client let the HTTPError of
//! `raise_for_status()` out). The error wanted, the call, the error raised
//! and the line of the code it left from are named.

use super::NOT_RAISED;

/// What opens the block that wants an error.
const RAISES: &str = "with pytest.raises(";

/// The note for a call that raised another error than its block wants;
/// nothing when the report shows no such call.
pub fn other(report: &str) -> String {
    if report.contains(NOT_RAISED) {
        return String::new();
    }
    let lines: Vec<&str> = report.lines().collect();
    let Some(at) = lines.iter().position(|l| l.starts_with('>')) else { return String::new() };
    let Some(want) = wanted(&lines[..at], indent(&lines[at][1..]) + 1) else {
        return String::new();
    };
    let Some(got) = lines[at..].iter().find_map(|l| raised(l)) else { return String::new() };
    if got.rsplit('.').next() == Some(want) {
        return String::new();
    }
    let place = (at..lines.len() - 1)
        .rev()
        .find_map(|i| frame(lines[i]).map(|f| (f, lines[i + 1].trim())))
        .map(|((path, n, f), code)| format!(", at {path} line {n} in {f}: `{code}`"))
        .unwrap_or_default();
    format!(
        "\nThe test wants {want} raised by `{}`, as the call sits in pytest.raises({want}), and \
         the code raised {got} instead{place}. Catch that error where it is raised and raise \
         {want} in its place, or check for the case before and raise {want}.\n",
        lines[at][1..].trim()
    )
}

/// How far a line is indented.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The error the block holding a line indented `deep` wants: the line above
/// it indented less must open a `raises` block of a single error.
fn wanted<'a>(above: &[&'a str], deep: usize) -> Option<&'a str> {
    let head = above.iter().rev().find(|l| !l.trim().is_empty() && indent(l) < deep)?;
    let rest = head.trim_start().strip_prefix(RAISES)?;
    let want = rest.split([')', ',']).next()?.trim();
    (!want.is_empty() && !want.starts_with('(')).then_some(want)
}

/// The error an `E` line names, as `name: message` or a bare name.
fn raised(line: &str) -> Option<&str> {
    let text = line.strip_prefix('E')?.trim();
    let name = text.split(':').next()?.trim();
    let named = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || "._".contains(c));
    named.then_some(name)
}

/// The path, line and function of a frame line of the code under test, as
/// `src/pkg/mod.py:14: in get`; not one of a test or of an installed library.
fn frame(line: &str) -> Option<(&str, &str, &str)> {
    let (path, rest) = line.split_once(':')?;
    let (n, f) = rest.split_once(": in ")?;
    let code = path.ends_with(".py") && !path.starts_with('/') && !path.starts_with("tests/");
    code.then_some((path, n, f))
}

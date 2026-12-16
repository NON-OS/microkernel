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

//! An input the code accepts where the test wants it refused. pytest shows
//! only that the answer did not start as wanted, and a coder given that
//! kept the branch that answered (benchmark project 50-pubsub, attempts
//! five and six of a run: the test sent `PUB onlytopic`, a PUB with no
//! message, wanted a line that starts with ERR, and got 'OK 0\n'). The
//! input the test sent last before that check is named with both answers.

/// The note for a failed `startswith` check that comes right after the
/// test sent a line; nothing otherwise.
pub fn prefixed(report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let Some(at) = lines.iter().position(|l| l.starts_with('>') && l.contains(".startswith("))
    else {
        return String::new();
    };
    let Some(want) = quoted(lines[at].split_once(".startswith(").map_or("", |p| p.1)) else {
        return String::new();
    };
    let Some(got) = lines[at..].iter().find_map(|l| {
        let (value, _) =
            l.trim_start_matches(['E', ' ', '+']).strip_prefix("where '")?.split_once("' = ")?;
        Some(value)
    }) else {
        return String::new();
    };
    let test = lines[..at].iter().rev().take_while(|l| !l.trim_start().starts_with("def test_"));
    let Some(sent) = test.map(|l| l.trim()).find(|l| l.contains(".send(")) else {
        return String::new();
    };
    format!(
        "\nThe test sent `{sent}` and wanted an answer that starts with {want}, and got \
         '{got}': the code accepted an input the test wants refused. Find the branch that \
         answered it, check there what this input lacks, and answer {want} for it.\n"
    )
}

/// The text of the first quoted string `text` holds.
fn quoted(text: &str) -> Option<&str> {
    let q = text.chars().find(|c| *c == '"' || *c == '\'')?;
    text.split(q).nth(1)
}

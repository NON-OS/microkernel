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

//! A request a test sends twice and wants another answer to the second
//! time. Each answer alone reads as a status the code sends by mistake,
//! and a coder told only which status it sent moved it back and forth
//! (benchmark project 43-url-shortener, attempts five and six of a run:
//! POST /shorten of the same URL wants 201 and then 200, the code sent 201
//! both times, and each attempt kept it). When the failed assertion comes
//! right after a request the same test made before, both checks are named
//! and the second answer is tied to what the first request stored.

/// The note for a request the failed test makes twice; nothing when the
/// request it failed after is its first.
pub fn repeated(report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let Some(at) = lines.iter().position(|l| l.starts_with('>') && l.contains("assert ")) else {
        return String::new();
    };
    let test: Vec<&str> = (lines[..at].iter().rev())
        .take_while(|l| !l.trim_start().starts_with("def test_"))
        .map(|l| l.trim())
        .collect();
    let Some((last, call)) = test.iter().enumerate().find_map(|(k, l)| Some((k, sent(l)?))) else {
        return String::new();
    };
    let Some(first) = test[last + 1..].iter().position(|l| sent(l) == Some(call)) else {
        return String::new();
    };
    let checked = test[last + 1..last + 1 + first].iter().rev();
    let mut answered = checked.copied().take_while(|l| sent(l).is_none());
    let Some(before) = answered.find(|l| l.starts_with("assert ")) else {
        return String::new();
    };
    format!(
        "\nThe test sends `{call}` twice and checks each answer: first `{before}`, then `{}`, \
         which failed. The same request wants another answer the second time, so the server \
         must read what the first one stored: where it answers that request, look the request \
         up first, and choose the answer by what is stored already.\n",
        lines[at][1..].trim()
    )
}

/// The call a test line binds to names, as `st, body = raw(port, "GET", "/")`.
fn sent(line: &str) -> Option<&str> {
    let (names, call) = line.split_once(" = ")?;
    let bound = names.chars().all(|c| c.is_alphanumeric() || "_, ".contains(c));
    (bound && call.contains('(')).then_some(call)
}

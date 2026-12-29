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

//! The reviewer: a version the sealed test passed, read by the model once
//! more before it ships. It answers APPROVE, or REJECT and its reason; any
//! other answer is not an approval, and the reason says so.

use alloc::format;
use alloc::string::{String, ToString};

use crate::sealed::Sealed;

/// What the reviewer said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Approve,
    Reject(String),
}

/// What the reviewer is asked.
pub fn ask(goal: &str, target: &str, text: &str, sealed: &Sealed) -> String {
    format!(
        "You review Python 3 code before it ships.\n         Goal: {goal}\n         The sealed test {path} passes with this file. Read it for what the goal asks that the          test does not hold: code that only answers the test values, missing cases, or anything          that reads or writes outside its own work.\n         FILE: {target}\n```python\n{text}```\n         FILE: {path}\n```python\n{test}```\n         Answer with one line: APPROVE, or REJECT: and the reason in one sentence.\n",
        path = sealed.path,
        test = sealed.text,
    )
}

/// The verdict of the reviewer in `answer`: its first line that says anything.
pub fn said(answer: &str) -> Said {
    let line = answer.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    let line = line.trim_start_matches(['*', '#', '`', ' ']);
    let word = line.trim_end_matches(['.', '!', ' ', '*', '`']).to_ascii_uppercase();
    if word == "APPROVE" || word == "APPROVED" {
        return Said::Approve;
    }
    if let Some(rest) = strip_ci(line, "REJECT") {
        let why = rest.trim_start_matches([':', ' ', '-']).trim();
        let why = if why.is_empty() { "no reason given" } else { why };
        return Said::Reject(why.to_string());
    }
    Said::Reject(format!("the reviewer answered neither APPROVE nor REJECT: {}", short(line)))
}

fn strip_ci<'a>(s: &'a str, head: &str) -> Option<&'a str> {
    (s.len() >= head.len() && s[..head.len()].eq_ignore_ascii_case(head)).then(|| &s[head.len()..])
}

fn short(s: &str) -> &str {
    match s.char_indices().nth(80) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

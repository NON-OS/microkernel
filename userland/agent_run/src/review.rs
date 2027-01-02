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
//! more before it ships. It reads the target file alone: the sealed test
//! was approved by the person, is not for the coder to change, and passed,
//! so it is not up for review and its text is not shown. It answers
//! APPROVE, or REJECT and its reason with a proof the run can check
//! (objection.rs); any other answer is not an approval, and the reason says
//! so.

use alloc::format;
use alloc::string::{String, ToString};

use crate::lang::Lang;
use crate::sealed::Sealed;

/// What the reviewer said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Approve,
    Reject(String),
}

/// What the reviewer is asked: whether the file does what the goal asks
/// for every input, not only fixed values, and keeps to its own work. The
/// sealed test is named as passed and left out.
pub fn ask(goal: &str, target: &str, text: &str, sealed: &Sealed) -> String {
    ask_in(Lang::Python, goal, target, text, sealed)
}

/// `ask`, for a file in `lang`.
pub fn ask_in(lang: Lang, goal: &str, target: &str, text: &str, sealed: &Sealed) -> String {
    format!(
        "You review {name} code before it ships.\n\
         Goal: {goal}\n\
         The sealed test {path} passed with the file below. The person approved that test; \
         it is not up for review, and its cases are not yours to judge.\n\
         Judge the file only. REJECT it if it does not do what the goal asks for every input \
         (for example it answers fixed values, has the wrong sign or is off by one), or if it \
         reads or writes anything outside its own work: files, the network or the environment. \
         Otherwise APPROVE it.\n\
         An objection must be one the run can check, or it is not held. Under REJECT, give \
         either a call of the file and the value the goal wants of it, on two lines:\n\
         INPUT: add(-1, -2)\n\
         EXPECT: -3\n\
         which is run against the file, or the line that reads or writes outside its work:\n\
         LINE: 4\n\
         Arguments and values are literals: {literals}.\n\
         FILE: {target}\n```{fence}\n{text}```\n\
         Answer APPROVE, or REJECT: and the reason in one sentence about the file, then its \
         INPUT and EXPECT lines or its LINE line.\n",
        path = sealed.path,
        name = lang.name(),
        fence = lang.fence(),
        literals = crate::objection::literals(lang),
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

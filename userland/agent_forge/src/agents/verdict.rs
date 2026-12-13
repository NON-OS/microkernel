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
//! The verdict of a reviewer: its last `VERDICT:` line, or, when it wrote none,
//! the first APPROVE or REJECT it says. An answer that says neither is a
//! rejection: nothing merges without an approval.

pub fn approves(answer: &str) -> bool {
    verdict(answer).unwrap_or(false)
}

/// Whether the answer approves, rejects, or says neither.
pub fn verdict(answer: &str) -> Option<bool> {
    let stated = answer.lines().rev().find_map(|l| {
        let l = l.trim().trim_matches(['*', '`']).to_ascii_uppercase();
        l.strip_prefix("VERDICT:").map(|v| v.trim().to_string())
    });
    if let Some(v) = stated {
        return Some(v.starts_with("APPROVE"));
    }
    let upper = answer.to_ascii_uppercase();
    match (upper.find("APPROVE"), upper.find("REJECT")) {
        (Some(a), Some(r)) => Some(a < r),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        (None, None) => None,
    }
}

/// Whether the answer to `WHICH` (`reviewer.rs`) says the test is wrong,
/// the change is, or neither, by its last line naming one.
pub fn blames(answer: &str) -> Option<bool> {
    answer.lines().rev().find_map(|l| {
        let l = l.trim().trim_matches(['*', '`']).to_ascii_uppercase();
        match l.strip_prefix("WRONG:")?.trim() {
            "TEST" => Some(true),
            "CHANGE" => Some(false),
            _ => None,
        }
    })
}

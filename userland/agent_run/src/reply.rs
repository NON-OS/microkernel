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

//! The file a model's answer carries: the first fenced block, and the
//! path the answer names for it.

use alloc::string::{String, ToString};

/// The path and text of the file in `answer`: `path` from a line
/// `FILE: <path>` before the block, else `default`; the text is the body of
/// the first ``` fence. None when the answer holds no closed fence.
pub fn file(answer: &str, default: &str) -> Option<(String, String)> {
    let open = answer.find("```")?;
    let body_at = open + answer[open..].find('\n')? + 1;
    let close = answer[body_at..].find("```")? + body_at;
    let path = answer[..open]
        .lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix("FILE:").map(|p| p.trim().to_string()))
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| default.to_string());
    Some((path, answer[body_at..close].to_string()))
}

/// Whether `path` stays inside the run's folder: relative, no `..`.
pub fn inside(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.split('/').any(|p| p == "..")
        && !path.contains('\\')
}

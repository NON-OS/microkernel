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

//! The language a project is written and tested in, read from the words
//! of the request: a shell script, JavaScript for Node, or Python, which a
//! request that names no language also gets. The user reads the tests
//! before approving them, so a language read wrongly is seen, not built.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Python,
    Shell,
    Node,
}

impl Lang {
    /// The language the request names first; Python when it names none.
    /// `shell` alone names none (a shell sort is not a shell script): it
    /// counts before `script`, as `sh` and `bash` do, or after `posix`.
    pub fn of(prompt: &str) -> Lang {
        let lower = prompt.to_lowercase();
        let kept = |c: char| c.is_ascii_alphanumeric() || c == '.';
        let words: Vec<&str> = (lower.split(|c| !kept(c)))
            .map(|w| w.trim_matches('.'))
            .filter(|w| !w.is_empty())
            .collect();
        let named = |k: usize| {
            let (word, next) = (words[k], words.get(k + 1).copied().unwrap_or(""));
            let last = if k > 0 { words[k - 1] } else { "" };
            match word {
                "python" | "python3" | "pytest" => Some(Lang::Python),
                "javascript" | "node" | "nodejs" | "node.js" | "js" => Some(Lang::Node),
                "shell" | "sh" | "bash" if next.starts_with("script") => Some(Lang::Shell),
                "shell" | "sh" if last == "posix" => Some(Lang::Shell),
                w if w.ends_with(".py") => Some(Lang::Python),
                w if w.ends_with(".sh") => Some(Lang::Shell),
                w if w.ends_with(".js") || w.ends_with(".mjs") => Some(Lang::Node),
                _ => None,
            }
        };
        (0..words.len()).find_map(named).unwrap_or(Lang::Python)
    }

    /// What its test files end with.
    pub fn ext(self) -> &'static str {
        match self {
            Lang::Python => "py",
            Lang::Shell => "sh",
            Lang::Node => "js",
        }
    }
}

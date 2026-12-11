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

//! The source of a capsule, read for the syscalls it makes.

use std::path::Path;

use super::capsule_dir;

/// Each `mk_name(`, and each of the safe forms of libc (SAFE_NAMES), the capsule
/// source calls, in src/ and every directory
/// under it, so a module split into its own directory is still read.
pub(super) fn calls(capsule: &str) -> Vec<String> {
    let mut out = Vec::new();
    scan(&capsule_dir(capsule).join("src"), &mut out);
    out
}

fn scan(dir: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("src/") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            scan(&path, out);
            continue;
        }
        let text = std::fs::read_to_string(path).expect("source");
        let starts = text.match_indices("mk_").map(|(i, _)| i);
        let safe = super::SAFE_NAMES.iter().flat_map(|n| text.match_indices(n).map(|(i, _)| i));
        let mut at: Vec<usize> = starts.chain(safe).collect();
        at.sort_unstable();
        for i in at {
            let word: String =
                text[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            let before = text[..i].chars().next_back();
            let called = text[i + word.len()..].starts_with('(');
            if called
                && !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
                && !out.contains(&word)
            {
                out.push(word);
            }
        }
    }
}

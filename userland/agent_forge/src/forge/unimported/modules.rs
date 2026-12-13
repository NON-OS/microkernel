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
//! A module of the standard library a written file uses and never
//! imports. Python raises NameError only when that line runs, and in a
//! server that is a thread whose error the test sees as a closed
//! connection (benchmark project 49-health-retry, attempt six: server.py
//! called json.dumps and client.py caught socket.error, and neither file
//! imported them; 25-csv-sum, attempt four, built
//! argparse.ArgumentParser with no import). The files are read as text,
//! never run.

use crate::tree::Change;

/// The modules looked for: those a small model calls by name most often.
const MODULES: [&str; 13] = [
    "argparse",
    "base64",
    "hashlib",
    "json",
    "math",
    "os",
    "random",
    "re",
    "socket",
    "struct",
    "sys",
    "threading",
    "time",
];

/// For each written Python file, the first line that calls a module
/// above that no import line of the file names.
pub fn modules(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let code: Vec<&str> = text.lines().filter(|l| !l.trim().starts_with('#')).collect();
        for m in MODULES {
            if code.iter().any(|l| imports(l, m)) {
                continue;
            }
            let Some(line) = code.iter().find(|l| calls(l, m)) else { continue };
            out.push_str(&format!(
                "\n{} uses {m} and never imports it: `{}` raises NameError when it runs. \
                 Add `import {m}` at the top of {}.\n",
                c.path,
                line.trim(),
                c.path
            ));
        }
    }
    out
}

/// Whether a line imports the module, in any form that binds its name.
fn imports(line: &str, m: &str) -> bool {
    let words = || line.split(|c: char| !(c.is_alphanumeric() || c == '_'));
    let start = line.trim_start();
    (start.starts_with("import ") || start.starts_with("from ")) && words().any(|w| w == m)
}

/// Whether a line calls the module by its own name: `m.` that no letter,
/// digit, underscore or dot comes before.
fn calls(line: &str, m: &str) -> bool {
    let dot = format!("{m}.");
    line.match_indices(&dot).any(|(at, _)| {
        line[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'))
    })
}

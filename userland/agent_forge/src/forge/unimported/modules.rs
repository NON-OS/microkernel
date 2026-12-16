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
//! argparse.ArgumentParser with no import). So is a type of typing a hint
//! indexes: 45-message-board, attempts five and six of a later run, wrote
//! `-> Tuple[int, Callable[[], None]]` with no import of Tuple. So is a
//! name called bare that lives in a module, as SimpleNamespace in types.
//! The files are read as text, never run.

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

/// The types of typing a small model writes in a hint most often.
const TYPES: [&str; 6] = ["Callable", "Dict", "List", "Optional", "Tuple", "Union"];

/// Names a small model calls bare, with the module that holds each.
const NAMES: [(&str, &str); 9] = [
    ("HTTPServer", "http.server"),
    ("SimpleNamespace", "types"),
    ("ThreadingHTTPServer", "http.server"),
    ("defaultdict", "collections"),
    ("deque", "collections"),
    ("namedtuple", "collections"),
    ("parse_qs", "urllib.parse"),
    ("urlparse", "urllib.parse"),
    ("urlsplit", "urllib.parse"),
];

/// Whether `name` is a module, type or name looked for above.
pub(super) fn known(name: &str) -> bool {
    MODULES.contains(&name) || TYPES.contains(&name) || NAMES.iter().any(|(n, _)| *n == name)
}

/// For each written Python file, the first line that calls a module above,
/// indexes a type above or calls a name above, that no import line of the
/// file names and the file does not define.
pub fn modules(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let code: Vec<&str> = text.lines().filter(|l| !l.trim().starts_with('#')).collect();
        let modules = MODULES.map(|m| (m, '.', format!("import {m}")));
        let types = TYPES.map(|t| (t, '[', format!("from typing import {t}")));
        let names = NAMES.map(|(n, m)| (n, '(', format!("from {m} import {n}")));
        for (m, mark, import) in modules.into_iter().chain(types).chain(names) {
            if code.iter().any(|l| imports(l, m) || defines(l, m)) {
                continue;
            }
            let Some(line) = code.iter().find(|l| uses(l, m, mark)) else { continue };
            out.push_str(&format!(
                "\n{} uses {m} and never imports it: `{}` raises NameError when it runs. \
                 Add `{import}` at the top of {}.\n",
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

fn defines(line: &str, m: &str) -> bool {
    let start = line.trim_start();
    [format!("def {m}("), format!("class {m}"), format!("{m} =")]
        .iter()
        .any(|d| start.starts_with(d.as_str()))
}

/// Whether a line uses the name by itself: `m.`, or `m[` for a type, that
/// no letter, digit, underscore or dot comes before.
fn uses(line: &str, m: &str, mark: char) -> bool {
    let dot = format!("{m}{mark}");
    line.match_indices(&dot).any(|(at, _)| {
        line[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'))
    })
}

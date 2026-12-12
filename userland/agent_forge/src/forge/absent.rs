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
//! A module of the project that the code or a test imports and the attempt
//! did not write. A coder asked for every file the task needs, in full,
//! after a failure in one of them, tends to write that one alone, and the
//! next run stops on the import of the file left out (benchmark project
//! 45-message-board, attempts two and four, wrote src/board/server.py and
//! not src/board/client.py, which its sealed test imports). Where the
//! module is in a package the attempt wrote other files of, the file to
//! write and the names the import takes are named.

use crate::tree::Change;

const MARK: &str = "ModuleNotFoundError: No module named '";

/// For each module of a package the attempt wrote that the report says
/// is missing and the attempt did not write, a sentence for the next one.
pub fn absent(changes: &[Change], report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let mut out = String::new();
    for (k, line) in lines.iter().enumerate() {
        let Some((_, rest)) = line.split_once(MARK) else { continue };
        let Some((module, _)) = rest.split_once('\'') else { continue };
        let Some((package, _)) = module.rsplit_once('.') else { continue };
        let file = format!("src/{}.py", module.replace('.', "/"));
        let folder = format!("src/{}/", package.replace('.', "/"));
        let init = format!("src/{}/__init__.py", module.replace('.', "/"));
        let wrote = |p: &str| changes.iter().any(|c| c.path == p && c.after.is_some());
        let beside = changes.iter().any(|c| c.path.starts_with(&folder) && c.after.is_some());
        if !beside || wrote(&file) || wrote(&init) {
            continue;
        }
        let from = format!("from {module} import ");
        let names = lines[..k].iter().rev().find_map(|l| l.trim().strip_prefix(&from));
        let names = names.map(|n| format!(", with {n}")).unwrap_or_default();
        let note = format!(
            "\nThe module {module} is imported, and the attempt wrote no {file}: write {file}{names}, \
             in full, beside the other files of {package}.\n"
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}

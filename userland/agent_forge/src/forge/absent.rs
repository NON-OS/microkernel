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
//! write and the names the import takes are named, with the files of the
//! package the attempt wrote, to be written again in the same answer: told
//! of the missing file alone, a coder wrote it and left out the one it had
//! (45-message-board in a later run, attempts three and four, each wrote
//! one of server.py and client.py). A package with no
//! __init__.py says the same as an import of a name from a package of
//! unknown location (project 46-counter-service, attempt one, wrote
//! src/counters/server.py and its test imports client from counters).

mod items;
mod keyed;
mod slept;

use crate::tree::Change;

pub use items::items;
pub use keyed::keyed;
pub use slept::slept;

const MARK: &str = "ModuleNotFoundError: No module named '";
const NAME: &str = "ImportError: cannot import name '";
const NOWHERE: &str = " (unknown location)";

/// The dotted name of the module a line of a report says is missing.
fn missing(line: &str) -> Option<String> {
    if let Some((_, rest)) = line.split_once(MARK) {
        return rest.split_once('\'').map(|(module, _)| module.to_string());
    }
    let (_, rest) = line.strip_suffix(NOWHERE)?.split_once(NAME)?;
    let (name, from) = rest.split_once("' from '")?;
    Some(format!("{}.{name}", from.strip_suffix('\'')?))
}

/// For each module of a package the attempt wrote that the report says
/// is missing and the attempt did not write, a sentence for the next one.
pub fn absent(changes: &[Change], report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let mut out = String::new();
    for (k, line) in lines.iter().enumerate() {
        let Some(module) = missing(line) else { continue };
        let Some((package, _)) = module.rsplit_once('.') else { continue };
        let file = format!("src/{}.py", module.replace('.', "/"));
        let folder = format!("src/{}/", package.replace('.', "/"));
        let init = format!("src/{}/__init__.py", module.replace('.', "/"));
        let wrote = |p: &str| changes.iter().any(|c| c.path == p && c.after.is_some());
        let beside = changes.iter().filter(|c| c.path.starts_with(&folder) && c.after.is_some());
        let beside: Vec<&str> = beside.map(|c| c.path.as_str()).collect();
        if beside.is_empty() || wrote(&file) || wrote(&init) {
            continue;
        }
        let from = format!("from {module} import ");
        let names = lines[..k].iter().rev().find_map(|l| l.trim().strip_prefix(&from));
        let names = names.map(|n| format!(", with {n}")).unwrap_or_default();
        let note = format!(
            "\nThe module {module} is imported, and the attempt wrote no {file}: write {file}{names}, \
             in full, and in the same answer {} again, in full: a file an answer leaves out is \
             not there in the next run.\n",
            beside.join(" and ")
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}

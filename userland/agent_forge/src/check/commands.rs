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

//! The commands that check and run a test file by what it is written in.
//! C, Rust and Python files are built first (`build`); these run the rest.

use std::path::PathBuf;

use super::build::rustc;

fn argv(cmd: &[&str], path: &str) -> Vec<String> {
    cmd.iter().map(|a| a.to_string()).chain([path.to_string()]).collect()
}

/// The command that runs the test file at `path` in the box, for a file
/// that is not built first.
pub fn command(path: &str) -> Option<Vec<String>> {
    let cmd: &[&str] = match path.rsplit_once('.').map(|(_, e)| e)? {
        "sh" => &["sh"],
        "js" | "mjs" => &["node", "--test"],
        _ => return None,
    };
    Some(argv(cmd, path))
}

/// The command that only checks the test file at `path` is well formed. A
/// compiled file is checked as its compiler reads it, names included.
pub fn parse_command(path: &str, tools: &[PathBuf]) -> Option<Vec<String>> {
    let rustc = rustc(tools);
    let cmd: &[&str] = match path.rsplit_once('.').map(|(_, e)| e)? {
        "py" => &["python3", "-c", "import ast, sys; ast.parse(open(sys.argv[1]).read())"],
        "sh" => &["sh", "-n"],
        "js" | "mjs" => &["node", "--check"],
        "c" => &["cc", "-std=c11", "-fsyntax-only"],
        "rs" => &[&rustc, "--edition", "2021", "--test", "--emit=metadata", "-o", "/tmp/check"],
        _ => return None,
    };
    Some(argv(cmd, path))
}

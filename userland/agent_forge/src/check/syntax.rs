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

//! Whether a source file the coder wrote parses at all, asked of its own
//! language in the box. A script with a syntax error fails every test that
//! runs it, each with the same error buried in its own output; said once,
//! ahead of the tests, it is the first thing the next attempt reads.

use super::commands::parse_command;
use super::runner::TEST_TIME;
use crate::jail::{run, Boxed};

/// The most of what a parser says that is passed on.
const SHOWN: usize = 600;

/// What the language of the file at `path` says of it when it does not
/// parse: nothing for a file that parses, for a language with no check
/// here (shell, Python and JavaScript have one), or when the box fails.
pub fn complaint(b: &Boxed, path: &str) -> Option<String> {
    let checked = ["sh", "py", "js", "mjs"];
    if !path.rsplit_once('.').is_some_and(|(_, e)| checked.contains(&e)) {
        return None;
    }
    let argv = parse_command(path, b.tools)?;
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let ran = run(b, &argv, TEST_TIME).ok()?;
    if ran.passed() {
        return None;
    }
    let said = ran.output.trim();
    let mut at = said.len().saturating_sub(SHOWN);
    while !said.is_char_boundary(at) {
        at += 1;
    }
    Some(said[at..].to_string())
}

/// What follows the path of a file that does not parse, as an attempt is
/// told of it.
pub const UNPARSED: &str = " does not parse, so no test could run it:";

/// The complaint about a source file the coder wrote, as its next attempt
/// is told it.
pub fn unparsed(b: &Boxed, path: &str) -> Option<String> {
    let said = complaint(b, path)?;
    let text = std::fs::read_to_string(b.worktree.join(path)).unwrap_or_default();
    let cut = super::cut(path, &text, &said).unwrap_or_default();
    Some(format!("{path}{UNPARSED}\n{said}\n{cut}"))
}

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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! The files an agent answer carries, as the coding agents of the forge
//! answer: a `FILE: path` line, then the whole file between ``` fences. An
//! answer still arriving gives its last file as far as it has come.

use alloc::vec::Vec;

/// A file in an answer: its path, and its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written<'a> {
    pub path: &'a str,
    pub lines: Vec<&'a str>,
    /// Whether its closing fence has arrived.
    pub whole: bool,
}

/// Every file `said` carries, in the order written.
pub fn files(said: &str) -> Vec<Written<'_>> {
    let mut out = Vec::new();
    let mut lines = said.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(path) = line.trim().strip_prefix("FILE:").map(str::trim) else {
            continue;
        };
        if !lines.peek().is_some_and(|l| l.trim_start().starts_with("```")) {
            continue;
        }
        lines.next();
        let mut file = Written { path, lines: Vec::new(), whole: false };
        for body in lines.by_ref() {
            if body.trim_start().starts_with("```") {
                file.whole = true;
                break;
            }
            file.lines.push(body);
        }
        out.push(file);
    }
    out
}

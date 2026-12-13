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
//! A request read with `.get` that JSON parsed into no object. json.loads
//! gives any JSON value, so a valid line such as `[1, 2]` is a list, and
//! `request.get("id")` raises AttributeError in the server, which the
//! test sees only as a reply that is not JSON (benchmark project
//! 47-calc-rpc, attempt six of a later run). When a traceback of the
//! report ends in that error, the written line it names is told to check
//! the type first. The files of the coder are read as text, never run.

use super::unended::written;
use crate::tree::Change;

/// The types JSON parses into that have no `.get`.
const SHAPES: [&str; 6] = ["list", "str", "int", "float", "bool", "NoneType"];

/// The written line each such traceback names, as a sentence for the next
/// attempt; nothing otherwise.
pub fn shaped(changes: &[Change], report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let mut out = String::new();
    for (k, line) in lines.iter().enumerate() {
        let Some(rest) = line.trim().strip_prefix("AttributeError: '") else { continue };
        let Some((shape, _)) = rest.split_once("' object has no attribute 'get'") else {
            continue;
        };
        if !SHAPES.contains(&shape) {
            continue;
        }
        let Some((c, code, n)) = lines[..k].iter().rev().find_map(|l| {
            let (path, rest) = l.trim().strip_prefix("File \"")?.split_once("\", line ")?;
            let n: usize = rest.split_once(',')?.0.parse().ok()?;
            written(changes, path, n).map(|(c, code)| (c, code, n))
        }) else {
            continue;
        };
        let note = format!(
            "\nIn {}, line {n}, `{code}` calls .get on a {shape}: json.loads gives any JSON \
             value, so a valid line that holds no object is a list, a string or a number. \
             Check isinstance(value, dict) first, and answer a request that is not an \
             object with the error the test asks for.\n",
            c.path
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}

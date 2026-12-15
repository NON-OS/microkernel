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

//! A function a test unpacks into N names that returns another number of
//! values. Python names only the test line, as "too many values to unpack
//! (expected 2)", so each return of the function with another count is
//! named.

use super::bare::unpacked;
use crate::tree::Change;

const COUNT: &str = "values to unpack (expected ";

/// Each return line of a written definition of the unpacked function that
/// gives a number of values other than the test expects.
pub fn counted(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    let Some((line, name, error)) = unpacked(report, COUNT) else { return out };
    let Some(want) = error.split(COUNT).nth(1).and_then(|r| r.split([')', ',']).next()) else {
        return out;
    };
    let Ok(want) = want.parse::<usize>() else { return out };
    let head = format!("def {name}(");
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        let lines: Vec<&str> = text.lines().collect();
        for (at, def) in lines.iter().enumerate().filter(|(_, l)| l.trim().starts_with(&head)) {
            let depth = indent(def);
            let mut nested = None;
            for (n, l) in lines.iter().enumerate().skip(at + 1) {
                if l.trim().is_empty() {
                    continue;
                }
                if indent(l) <= depth {
                    break;
                }
                if nested.is_some_and(|d| indent(l) > d) {
                    continue;
                }
                nested = l.trim().starts_with("def ").then(|| indent(l));
                let Some(ret) = l.trim().strip_prefix("return ") else { continue };
                // One value may be a call that returns a tuple: only a written
                // tuple is counted.
                let got = values(ret);
                if got > 1 && got != want {
                    out.push_str(&format!(
                        "\nIn {}, line {}, `return {ret}` gives {got} values, and the test \
                         unpacks {want}: `{line}`. Return the {want} values the test unpacks, \
                         in that order.\n",
                        c.path,
                        n + 1
                    ));
                }
            }
        }
    }
    out
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn values(expr: &str) -> usize {
    let expr = expr.trim().trim_end_matches(',');
    let inner = match expr.strip_prefix('(').and_then(|e| e.strip_suffix(')')) {
        Some(inner) if one_pair(inner) => inner.trim().trim_end_matches(','),
        _ => expr,
    };
    let (mut depth, mut quote, mut commas) = (0i32, None, 0);
    for ch in inner.chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(ch),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, ',') if depth == 0 => commas += 1,
            _ => {}
        }
    }
    commas + 1
}

// `(a)(b)` stripped of its outer brackets is `a)(b`, which closes below
// its start.
fn one_pair(text: &str) -> bool {
    let mut depth = 0i32;
    for ch in text.chars() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return false;
        }
    }
    true
}

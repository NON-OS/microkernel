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

//! What a test of a part of a split path gives for the path a test asked
//! for, worked out from the parts: a coder told what each index holds
//! still wrote the test that sent its route to the 404. A quoted name the
//! path holds at another index is named with that index: told that
//! `path_parts[2] != 'incr'` is True, the 14B coder of a later run kept
//! comparing index 2 with 'incr' (46-counter-service, attempt six).

/// What each test on `line` of an index of `name` against a quoted string,
/// or of `len(name)` against a number, gives for `list`, as
/// "`parts[2] != 'incr'` is True".
pub(super) fn compared(line: &str, name: &str, list: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _) in line.match_indices(&format!("{name}[")) {
        let joined = line[..at].chars().last();
        if joined.is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.') {
            continue;
        }
        let rest = &line[at + name.len() + 1..];
        let Some((index, tail)) = rest.split_once(']') else { continue };
        let Some((op, lit)) = operator(tail, &["==", "!="]) else { continue };
        let Some(quote) = lit.chars().next().filter(|q| *q == '\'' || *q == '"') else { continue };
        let Some((text, _)) = lit[1..].split_once(quote) else { continue };
        let Ok(i) = index.parse::<isize>() else { continue };
        let slot = if i < 0 { list.len() as isize + i } else { i };
        let Some(part) = usize::try_from(slot).ok().and_then(|k| list.get(k)) else { continue };
        let same = part.trim_matches('\'') == text;
        let expr = format!("{name}[{index}] {op} {quote}{text}{quote}");
        let held = list.iter().position(|p| p.trim_matches('\'') == text).filter(|_| !same);
        let held =
            held.map_or(String::new(), |j| format!(", as {quote}{text}{quote} is {name}[{j}]"));
        out.push(format!("`{expr}` is {}{held}", truth(same == (op == "=="))));
    }
    for (at, _) in line.match_indices(&format!("len({name})")) {
        let tail = &line[at + name.len() + 5..];
        let Some((op, lit)) = operator(tail, &["==", "!=", "<=", ">=", "<", ">"]) else { continue };
        let digits: String = lit.chars().take_while(char::is_ascii_digit).collect();
        let Ok(n) = digits.parse::<usize>() else { continue };
        let k = list.len();
        let holds = match op {
            "==" => k == n,
            "!=" => k != n,
            "<=" => k <= n,
            ">=" => k >= n,
            "<" => k < n,
            _ => k > n,
        };
        out.push(format!("`len({name}) {op} {n}` is {}", truth(holds)));
    }
    out
}

/// The first of `ops` that `tail` opens with, past spaces, and what
/// follows it, past spaces.
fn operator<'a>(tail: &'a str, ops: &[&'static str]) -> Option<(&'static str, &'a str)> {
    let tail = tail.trim_start();
    ops.iter().find_map(|op| Some((*op, tail.strip_prefix(op)?.trim_start())))
}

/// A truth as Python writes it.
fn truth(holds: bool) -> &'static str {
    if holds {
        "True"
    } else {
        "False"
    }
}

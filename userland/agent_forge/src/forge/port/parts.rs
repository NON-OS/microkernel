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
//! A request path split by '/' and read by index. "/a/b/c".split('/') is
//! ['', 'a', 'b', 'c']: the empty string before the first '/' takes index
//! 0, and a handler that counts from the first name reads every part one
//! place off and answers 404 to the routes it serves (benchmark project
//! 46-counter-service, attempt six of a later run: path_parts[2] != 'incr'
//! for /counters/hits/incr). When an error line of a report holds a 404
//! and the report quotes the path a test asked for, each written line that
//! splits a path by '/' is named with the list that path gives, and with
//! what each index the lines after it in its function read holds there:
//! told only that the names start at index 1, the coder of that run wrote
//! the same index again. A path of one name counts too, and an index read
//! off the split itself is named with what it holds: 41-kv-store, the last
//! attempt of a later run, routed GET /kv with `self.path.split('/')[-1]`
//! and tested it against '', and it is 'kv'. A 404 only
//! in the name of a test that passed says nothing (42-todo-api, attempts
//! three to five of a later run, whose failure was a title from an earlier
//! test). The files of the coder are read as text, never run.

use crate::tree::Change;

/// A split read by index on the line that makes it.
const INDEXED: &str = "split('/')[";

/// Each written Python line that splits a path by '/', with the parts of
/// the first path a failed test line asked for, when an error line of the
/// report holds a 404; nothing otherwise.
pub fn parts(changes: &[Change], report: &str) -> String {
    let error = |l: &str| l.trim_start().starts_with("E ") && l.contains("404");
    let Some(asked) = report.lines().any(error).then(|| asked(report)).flatten() else {
        return String::new();
    };
    let list: Vec<String> = asked.split('/').map(|p| format!("'{p}'")).collect();
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        for (code, n) in lines.iter().zip(1..) {
            if code.starts_with('#') || !code.contains("path.split('/')") {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {n}, `{code}`: for the {asked} the test asked for, the split \
                 gives [{}], so index 0 is the empty string before the first '/' and the \
                 names start at index 1.{} Read each index against that list.\n",
                c.path,
                list.join(", "),
                read(&lines[n..], code, &list)
            ));
        }
    }
    out
}

/// What each index read off the split in `code` holds, and each index of
/// the list `code` binds that the `after` lines of its function read:
/// " parts[2] is 'hits'." and the like; nothing when none is read.
fn read(after: &[&str], code: &str, list: &[String]) -> String {
    let mut said: Vec<String> = Vec::new();
    for (at, _) in code.match_indices(INDEXED) {
        let index = code[at + INDEXED.len()..].split(']').next().unwrap_or("");
        said.extend(held("split('/')", index, list));
    }
    let name = code.split_once(" = ").map(|(n, _)| n.trim()).unwrap_or_default();
    let bound = !name.is_empty() && name.chars().all(|ch| ch.is_alphanumeric() || ch == '_');
    let after = if bound { after } else { &[] };
    for line in after.iter().take_while(|l| !l.starts_with("def ")) {
        for (at, _) in line.match_indices(&format!("{name}[")) {
            let joined = line[..at].chars().last();
            if joined.is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.') {
                continue;
            }
            let index = line[at + name.len() + 1..].split(']').next().unwrap_or("");
            let Some(part) = held(name, index, list) else { continue };
            if !said.contains(&part) {
                said.push(part);
            }
        }
    }
    match said.is_empty() {
        true => String::new(),
        false => format!(" There {}.", said.join(", ")),
    }
}

/// What index `index` of `list`, read as `of[index]`, holds; nothing when
/// the index is no number.
fn held(of: &str, index: &str, list: &[String]) -> Option<String> {
    let i = index.parse::<isize>().ok()?;
    let slot = if i < 0 { list.len() as isize + i } else { i };
    Some(match usize::try_from(slot).ok().and_then(|k| list.get(k)) {
        Some(p) => format!("{of}[{index}] is {p}"),
        None => format!("{of}[{index}] is past its end"),
    })
}

/// The first path of one name or more a failed test line quotes.
fn asked(report: &str) -> Option<&str> {
    report.lines().filter(|l| l.trim_start().starts_with('>')).find_map(|l| {
        let path = l.split('"').skip(1).step_by(2).find(|s| s.starts_with('/'))?;
        let path = path.split('?').next()?;
        (path.len() > 1 && !path.contains(' ')).then_some(path)
    })
}

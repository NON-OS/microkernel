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

//! A request handler that never reads the path of a request: its do_GET
//! answers every GET alike, so a test that asks GET /health and then GET
//! /stats gets the answer of /health, and the report names no line of
//! the code. When the log of a report shows one method asked of two
//! routes or more, each written do_ method of a class for that method is
//! named when neither it nor a method of the class it calls on self reads
//! a path. The files of the coder are read as text, never run.

use crate::tree::Change;

/// Each written do_ method that a report shows asked of several routes and
/// that never reads a path, as a sentence for the next attempt;
/// nothing otherwise.
pub fn pathless(changes: &[Change], report: &str) -> String {
    let mut asked: Vec<(&str, Vec<&str>)> = Vec::new();
    for (method, route) in report.lines().filter_map(logged) {
        match asked.iter_mut().find(|(m, _)| *m == method) {
            Some((_, routes)) if !routes.contains(&route) => routes.push(route),
            Some(_) => {}
            None => asked.push((method, vec![route])),
        }
    }
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        let lines: Vec<&str> = text.lines().collect();
        for (k, def) in lines.iter().enumerate() {
            let Some((method, _)) =
                def.trim().strip_prefix("def do_").and_then(|d| d.split_once('('))
            else {
                continue;
            };
            let Some((_, routes)) = asked.iter().find(|(m, r)| *m == method && r.len() > 1) else {
                continue;
            };
            if class(&lines, k).is_some_and(|class| !routes_in(class, &lines[k..])) {
                out.push_str(&format!(
                    "\nIn {}, line {}, `{}` never reads self.path, so it answers every \
                     {m} alike: the test asked {m} {}, and each was answered \
                     as one. Route on urllib.parse.urlsplit(self.path).path, one branch for \
                     each route the task names, and send 404 for any other.\n",
                    c.path,
                    k + 1,
                    def.trim(),
                    routes.join(" and "),
                    m = method,
                ));
            }
        }
    }
    out
}

/// The lines of the class the line at `at` is in: from its `class` line
/// down to the next line indented no deeper than it.
fn class<'a>(lines: &'a [&'a str], at: usize) -> Option<&'a [&'a str]> {
    let deep = indent(lines[at]);
    let open = lines[..at].iter().rposition(|l| indent(l) < deep && !l.trim().is_empty())?;
    let head = lines[open].trim_start();
    if !head.starts_with("class ") {
        return None;
    }
    let ends = |l: &&str| !l.trim().is_empty() && indent(l) <= indent(lines[open]);
    let end = lines[open + 1..].iter().position(ends).map_or(lines.len(), |e| open + 1 + e);
    Some(&lines[open..end])
}

/// Whether the method that starts `from`, or a method of its `class` it
/// calls on self, has a line that is no comment and reads a path.
fn routes_in(class: &[&str], from: &[&str]) -> bool {
    let code = |l: &&&str| !l.trim_start().starts_with('#');
    let reads = |m: &[&str]| m.iter().filter(code).any(|l| l.contains("path"));
    let calls = |m: &[&str], name: &str| m.iter().filter(code).any(|l| l.contains(name));
    let own = body(from);
    let helper = |k: usize| {
        let name = class[k].trim().strip_prefix("def ")?.split_once('(')?.0;
        calls(own, &format!("self.{name}(")).then(|| reads(body(&class[k..])))
    };
    reads(own) || (0..class.len()).any(|k| helper(k) == Some(true))
}

/// The lines of the def that starts `from`, down to the next line indented
/// no deeper than it.
fn body<'a>(from: &'a [&'a str]) -> &'a [&'a str] {
    let ends = |l: &&str| !l.trim().is_empty() && indent(l) <= indent(from[0]);
    &from[..from[1..].iter().position(ends).map_or(from.len(), |e| e + 1)]
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The method and route, without its query, of a request a server log line
/// shows: `"GET /stats HTTP/1.1" 200 -`.
fn logged(line: &str) -> Option<(&str, &str)> {
    let (_, asked) = line.split_once('"')?;
    let (request, _) = asked.split_once('"')?;
    let mut words = request.split(' ');
    let (method, path, version) = (words.next()?, words.next()?, words.next()?);
    let route = path.split('?').next()?;
    (version.starts_with("HTTP/") && route.starts_with('/')).then_some((method, route))
}

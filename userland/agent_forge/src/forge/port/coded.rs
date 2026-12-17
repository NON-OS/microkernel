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

//! A status the test did not want, sent by a line the report never names.
//! A failed test shows only the two numbers, and the model mends the
//! assertion it reads where the cause is the line that chose the status
//! (benchmark project 43-url-shortener, attempts five and six: POST
//! /shorten answered `self.send_response(201 if code else 200)`, where
//! code is the code the request asked for, so a new link got 200, and the
//! coder was told only `assert (200 == 201)`). When a failed equality of
//! two statuses meets a line of the server log that answered the first,
//! each send_response of that status in the do_ method of the request is
//! named, with the condition that chose it. The files of the coder are
//! read as text, never run.

mod looped;
mod spelled;

use super::unsent::handler;
use crate::tree::Change;

/// Each written send_response of the status a failed test got, in the
/// do_ method of the request that got it; nothing otherwise.
pub fn coded(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    let Some((got, want)) = report.lines().find_map(statuses) else { return out };
    let Some((method, route)) = report.lines().rev().find_map(|l| logged(l, got)) else {
        return out;
    };
    let wanted = format!("do_{method}");
    let at = looped::looped(report);
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        let answered = lines.iter().enumerate().any(|(j, l)| {
            spelled::may_send(l, want) && handler(&lines, j) == Some(wanted.as_str())
        });
        for (k, line) in lines.iter().enumerate() {
            let code = line.trim();
            let Some(sent) = code.strip_prefix("self.send_response(") else { continue };
            let Some(when) = chosen(sent.trim_end_matches(')'), got) else { continue };
            if handler(&lines, k) != Some(wanted.as_str()) {
                continue;
            }
            // A line that sends the status alone is right for some request: the
            // cause is what brought this one there (41-kv-store, a store made
            // again for each request, was told to send 200 in place of 404).
            // With no line of the method sending the status wanted, no branch
            // tells this request apart (43-url-shortener sent 201 to every POST
            // and never 200 to a link asked for again).
            let advice = match (when.is_empty(), answered) {
                (true, true) => ", so the cause is what brought the request to it: the branch \
                                 above it or the data that branch reads"
                    .to_string(),
                (true, false) => format!(
                    ", and no line of {wanted} sends {want}, so no branch answers this request \
                     as the test wants: add the branch that tells it apart, and send {want} there"
                ),
                (false, _) => format!("{when}. Send {want} where the test wants it"),
            };
            out.push_str(&format!(
                "\nThe test wanted {want} for {method} {route} and was answered {got}. In {}, \
                 line {}, in {wanted}, `{code}` sends {got}{advice}.{at}\n",
                c.path,
                k + 1
            ));
        }
    }
    out
}

/// The status got and the status wanted of a failed equality of two
/// numbers, as `E       assert (200 == 201)`; the server log tells whether
/// the first was a status.
fn statuses(line: &str) -> Option<(u16, u16)> {
    let s = line.strip_prefix('E')?.trim().strip_prefix("assert ")?;
    let (got, want) = s.trim_start_matches('(').trim_end_matches(')').split_once(" == ")?;
    let (got, want) = (got.parse().ok()?, want.parse().ok()?);
    (got != want).then_some((got, want))
}

/// The method and path of a line of the server log that answered `got`,
/// as `"POST /shorten HTTP/1.1" 200 -`.
fn logged(line: &str, got: u16) -> Option<(&str, &str)> {
    let (request, rest) = line.split_once(" HTTP/1.")?;
    let (_, request) = request.rsplit_once('"')?;
    let after = rest.split_once("\" ")?.1;
    after.split(' ').next()?.parse::<u16>().ok().filter(|s| *s == got)?;
    request.split_once(' ')
}

/// When the argument `sent` of a send_response sends `got`: always, as
/// "", or under the condition of `a if c else b`; None when it never does.
fn chosen(sent: &str, got: u16) -> Option<String> {
    let n = got.to_string();
    if sent == n {
        return Some(String::new());
    }
    let (yes, rest) = sent.split_once(" if ")?;
    let (cond, no) = rest.split_once(" else ")?;
    match (yes == n, no == n) {
        (true, false) => Some(format!(" when `{cond}` holds")),
        (false, true) => Some(format!(" when `{cond}` does not hold")),
        _ => None,
    }
}

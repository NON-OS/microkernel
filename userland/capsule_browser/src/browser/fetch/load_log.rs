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

//! The last page loads this window made and how each ended, shown at
//! about:loads. The log is given each line too, but with the site put as
//! "a site" (`log_copy`): the sites a person visits are theirs, kept here
//! in memory until history is cleared, never on the log. A person with a
//! page that will not load has the browser in front of them, not a serial
//! cable: here they read why without either.

use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

use spin::Mutex;

use super::wire::Wire;

/// Lines kept; the oldest goes first.
const KEPT: usize = 60;

static LINES: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// Keep `line`, and give the log its copy without the site.
pub fn note<W: Wire>(w: &mut W, line: &str) {
    w.trace(log_copy(line).as_bytes());
    keep(line);
}

/// `line` as the log is given it: every mention of the host of its load,
/// in the reason as at the start, put as "a site".
pub fn log_copy(line: &str) -> String {
    let host =
        line.strip_prefix("[BROWSER] ").and_then(|rest| rest.split_once(": ")).map(|(h, _)| h);
    match host {
        Some(host) if !host.is_empty() => line.replace(host, "a site"),
        _ => String::from(line),
    }
}

/// Keep `line` only, for a caller with no wire to hand.
pub fn keep(line: &str) {
    let mut lines = LINES.lock();
    if lines.len() >= KEPT {
        lines.pop_front();
    }
    lines.push_back(String::from(line.trim_end()));
}

/// Forget every kept line, as clearing history does.
pub fn clear() {
    LINES.lock().clear();
}

/// Forget the kept lines of every host `gone` names, as forgetting a site
/// does. Each line starts "[BROWSER] host:", the host of its load.
pub fn forget_hosts(gone: impl Fn(&str) -> bool) {
    LINES.lock().retain(|l| !line_host(l).is_some_and(&gone));
}

/// The host a kept line is of.
pub fn line_host(line: &str) -> Option<&str> {
    line.strip_prefix("[BROWSER] ")?.split(": ").next()
}

/// The kept lines, oldest first.
pub fn lines() -> Vec<String> {
    LINES.lock().iter().cloned().collect()
}

/// about:loads, as a page.
pub fn page() -> String {
    let mut html = String::from(
        "<html><head><title>Page loads</title><style>\
         body{background:#10151a;color:#dbe6ee}\
         pre{white-space:pre-wrap;color:#cfe3ee}\
         p{color:#7fa6b8}</style></head><body><h1>Page loads</h1>\
         <p>How each page this window loaded ended, newest last: the stage it \
         stopped in and why, how long it took, how much arrived, and the network \
         it went over. The same lines go to the serial console as [BROWSER].</p><pre>",
    );
    let lines = lines();
    if lines.is_empty() {
        html.push_str("No page has been loaded in this window yet.");
    }
    for line in lines {
        escape(&mut html, &line);
        html.push('\n');
    }
    html.push_str("</pre></body></html>");
    html
}

fn escape(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
}

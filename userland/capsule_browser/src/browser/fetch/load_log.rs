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

/// `line` as the log is given it: the host of its load put as "a site"
/// wherever the line names it, and any other host, address or web address
/// in it as well (`unnamed`). The log says how a load ended, never where.
pub fn log_copy(line: &str) -> String {
    let host =
        line.strip_prefix("[BROWSER] ").and_then(|rest| rest.split_once(": ")).map(|(h, _)| h);
    let copy = unnamed(line);
    match host {
        Some(host) if !host.is_empty() => copy.replace(host, "a site"),
        _ => copy,
    }
}

/// `text` with each word that names a host put as "a site", and each web
/// address or IP address as "an address"; every other word as it was.
pub fn unnamed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let bracketed = word.split_once('[').and_then(|(_, r)| r.split_once(']')).map(|(i, _)| i);
        let wide = bracketed
            .unwrap_or_else(|| word.trim_matches(|c: char| !(c.is_alphanumeric() || c == ':')));
        if is_ipv6(wide) {
            let at = word.find(wide).unwrap_or(0);
            out.push_str(&word[..at]);
            out.push_str("an address");
            out.push_str(&word[at + wide.len()..]);
            continue;
        }
        let core = word.trim_matches(|c: char| !c.is_alphanumeric());
        let at = word.find(core).unwrap_or(0);
        let named = if core.is_empty() { None } else { named(core, &word[at + core.len()..]) };
        match named {
            Some(put) => {
                out.push_str(&word[..at]);
                out.push_str(put);
                out.push_str(&word[at + core.len()..]);
            }
            None => out.push_str(word),
        }
    }
    out
}

/// The services of this system a line may name: never a place visited.
pub const SERVICES: [&str; 4] = ["net.sockets", "net.dns", "net.socks5", "net.anon"];

/* What `core` stands for when it names a place: a web address (a scheme,
 * or a host before a path), an IP address, or a host. `after` is what
 * follows it in its word, so "https" of "https://" is seen whole. */
fn named(core: &str, after: &str) -> Option<&'static str> {
    if after.starts_with("://") || core.contains("://") {
        return Some("an address");
    }
    let place = core.split(['/', '?', '#']).next().unwrap_or(core);
    let path = place.len() < core.len();
    let (place, port) = match place.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => (h, true),
        _ => (place, false),
    };
    if is_ipv4(place) || is_ipv6(core) {
        return Some("an address");
    }
    if is_host(place) && !SERVICES.contains(&place) {
        return Some(if path || port { "an address" } else { "a site" });
    }
    None
}

fn is_ipv4(s: &str) -> bool {
    let labels: alloc::vec::Vec<&str> = s.split('.').collect();
    labels.len() == 4
        && labels
            .iter()
            .all(|l| !l.is_empty() && l.len() <= 3 && l.bytes().all(|b| b.is_ascii_digit()))
}

/* Two colons with a gap, or eight groups: never a time of day. */
fn is_ipv6(s: &str) -> bool {
    let hex = s.chars().all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.');
    let digits = s.chars().any(|c| c.is_ascii_hexdigit());
    hex && digits && (s.contains("::") || s.matches(':').count() == 7)
}

/* Labels joined by dots, none empty, the last of two letters or more. */
fn is_host(s: &str) -> bool {
    let ok = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let labels: alloc::vec::Vec<&str> = s.split('.').collect();
    let last = labels.last().copied().unwrap_or("");
    labels.len() >= 2
        && labels.iter().all(|l| !l.is_empty() && l.chars().all(ok))
        && last.chars().count() >= 2
        && last.chars().all(|c| c.is_alphabetic() || c == '-')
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
    let mut lines = LINES.lock();
    for l in lines.iter_mut() {
        crate::browser::shell::wipe::string(l);
    }
    lines.clear();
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
         it went over. The serial console gets each line as [BROWSER], with every site and \
         address left out.</p><pre>",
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

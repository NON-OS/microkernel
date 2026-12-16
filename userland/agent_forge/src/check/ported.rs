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

//! The ports of a failed test and the times its server logged, written
//! `<port>` and `<time>`. A server a test starts on port 0 is given another
//! free port in each run, and the Python http.server logs each request with
//! the time it came: a report that differs in them alone is, told to a
//! model, another question, so a run asked again does not repeat its
//! answers (benchmark project 41-kv-store, told `srv = 59301` in one run of
//! a commit and `srv = 39657` in the next, and answered otherwise). A port
//! is known where the report shows it after a local address, as a local
//! whose name says port, or under the key port of a dict pytest shows
//! (42-todo-api, `s = {'port': 40171, ...}` in one run and 41889 in the
//! next), and then masked wherever it stands.

/// `text` with each port it names and each time a server logged masked.
pub fn ported(text: &str) -> String {
    let ports = ports(text);
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        out.push_str(&timeless(&masked(line, &ports)));
    }
    out
}

/// The numbers `text` shows as ports: after `127.0.0.1:`, `localhost:`,
/// `('127.0.0.1', ` or the key `'port': ` of a dict, or as a local
/// `name = n` whose name holds `port`.
fn ports(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for line in text.lines() {
        let hosts =
            ["127.0.0.1:", "localhost:", "127.0.0.1', ", "localhost', ", "'port': ", "\"port\": "];
        for host in hosts {
            found.extend(line.match_indices(host).map(|(i, _)| digits(&line[i + host.len()..])));
        }
        let local = line.split_once(" = ").filter(|(name, _)| name.trim().contains("port"));
        found.extend(local.map(|(_, value)| value.trim()));
    }
    found.retain(|p| p.parse::<u16>().is_ok_and(|n| n >= 1024));
    found
}

/// The digits `s` starts with.
fn digits(s: &str) -> &str {
    &s[..s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len())]
}

/// `line` with each run of digits that is one of `ports` written `<port>`.
fn masked(line: &str, ports: &[&str]) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(i) = rest.find(|c: char| c.is_ascii_digit()) {
        let run = digits(&rest[i..]);
        let before = rest[..i].chars().last();
        let joined = before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
        out.push_str(&rest[..i]);
        out.push_str(if !joined && ports.contains(&run) { "<port>" } else { run });
        rest = &rest[i + run.len()..];
    }
    out.push_str(rest);
    out
}

/// `line` with each time the http.server logs, `[15/Dec/2026 14:55:40]`,
/// written `[<time>]`.
fn timeless(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        let stamp = rest[i..].get(..22).filter(|s| logged(s));
        out.push_str(if stamp.is_some() { "[<time>]" } else { "[" });
        rest = &rest[i + stamp.map_or(1, str::len)..];
    }
    out.push_str(rest);
    out
}

/// Whether `s` is `[dd/Mon/yyyy hh:mm:ss]`.
fn logged(s: &str) -> bool {
    let shape = "[00/Aaa/0000 00:00:00]";
    s.chars().zip(shape.chars()).all(|(c, k)| match k {
        '0' => c.is_ascii_digit(),
        'A' => c.is_ascii_uppercase(),
        'a' => c.is_ascii_lowercase(),
        _ => c == k,
    })
}

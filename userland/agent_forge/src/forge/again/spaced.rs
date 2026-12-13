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

//! An error text in the one form an error repeated reads in: its spaces,
//! its addresses and the order of the items of each dict or set it prints.
//! Python prints a dict in the order its keys went in, which a new attempt
//! may change, and the same error then reads as a new one (benchmark project
//! 32-dijkstra: five attempts in a row failed on one extra key, each with
//! the keys in another order, and none was told it was the same error).

/// `text` with its runs of spaces made one, the items of its dicts in one
/// order (`ordered`), and the hex digits of each `0x` address (six digits or
/// more) left out: an object printed by its address is at another address
/// on each run, and the error naming it is still the same.
pub fn spaced(text: &str) -> String {
    let text = ordered(text);
    let words = text.split_whitespace().map(|w| match w.split_once("0x") {
        Some((head, tail)) if tail.len() - hex(tail).len() >= 6 => {
            format!("{head}0x{}", hex(tail))
        }
        _ => w.to_string(),
    });
    words.collect::<Vec<_>>().join(" ")
}

/// `s` past the hex digits it opens with.
fn hex(s: &str) -> &str {
    s.trim_start_matches(|c: char| c.is_ascii_hexdigit())
}

/// `text` with the items of each brace pair that holds no other sorted, the
/// items being what lies between its `, ` separators.
fn ordered(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let (head, tail) = rest.split_at(open + 1);
        out.push_str(head);
        rest = tail;
        let Some(end) = tail.find(['{', '}']).filter(|&e| tail[e..].starts_with('}')) else {
            continue;
        };
        let mut items: Vec<&str> = tail[..end].split(", ").collect();
        items.sort_unstable();
        out.push_str(&items.join(", "));
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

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

//! abi/event_log_agents.toml read as the feed tests need it: each kind
//! number, the bytes of its fixed fields, and how many texts it has.

use std::fs;

/// Each kind number and the bytes of its fixed fields, and its text count, from the table.
pub(super) fn table() -> Vec<(u16, usize, usize)> {
    let toml =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../abi/event_log_agents.toml"))
            .unwrap_or_else(|e| panic!("{e}"));
    let mut out = Vec::new();
    let mut number = 0;
    for l in toml.lines() {
        if let Some(n) = l.strip_prefix("number = 0x") {
            number = u16::from_str_radix(n.trim(), 16).unwrap_or_else(|e| panic!("{e}"));
        }
        if let Some(b) = l.strip_prefix("body = \"") {
            let (mut fixed, mut texts) = (0, 0);
            // The meanings of a closed value, in parentheses, hold commas of their own.
            let mut bare = String::new();
            let mut depth = 0;
            for c in b.trim_end_matches('"').chars() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    c if depth == 0 => bare.push(c),
                    _ => {}
                }
            }
            for field in bare.split(", ") {
                let ty = field.split_whitespace().nth(1).unwrap_or_else(|| panic!("{field}"));
                match ty {
                    "u8" | "flag" => fixed += 1,
                    "u16" => fixed += 2,
                    "u32" => fixed += 4,
                    "u64" => fixed += 8,
                    "u128" => fixed += 16,
                    "u8[32]" => fixed += 32,
                    "text" => texts += 1,
                    t => panic!("a type the test does not know: {t}"),
                }
            }
            out.push((number, fixed, texts));
        }
    }
    out
}

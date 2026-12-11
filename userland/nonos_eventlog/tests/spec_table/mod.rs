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
//! Reading abi/event_log.toml without a TOML crate: its lines are simple
//! `key = value` pairs under `[section]` headers.

use std::collections::BTreeMap;

use nonos_eventlog::Kind;

const SPEC: &str = include_str!("../../../../abi/event_log.toml");

/// Every `key = value` under its `[section]`, comments and inline tables aside.
pub fn table() -> BTreeMap<(String, String), String> {
    let mut section = String::new();
    let mut out = BTreeMap::new();
    for line in SPEC.lines().map(str::trim) {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.to_string();
        } else if let Some((k, v)) = line.split_once(" = ") {
            out.insert(
                (section.clone(), k.trim().to_string()),
                v.trim().trim_matches('"').to_string(),
            );
        }
    }
    out
}

pub fn get(t: &BTreeMap<(String, String), String>, section: &str, key: &str) -> String {
    t.get(&(section.to_string(), key.to_string()))
        .unwrap_or_else(|| panic!("{section}.{key}"))
        .clone()
}

pub fn number(v: &str) -> u64 {
    match v.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).unwrap(),
        None => v.parse().unwrap(),
    }
}

pub fn snake(kind: Kind) -> String {
    let mut out = String::new();
    for (i, c) in format!("{kind:?}").chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// The bytes the fixed fields of a body take, and whether it ends in text.
pub fn fixed_len(body: &str) -> (usize, bool) {
    let mut len = 0;
    let mut text = false;
    let mut plain = String::new();
    let mut depth = 0;
    for c in body.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            c if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    for field in plain.split(", ") {
        let ty = field.split_whitespace().nth(1).unwrap();
        let (base, count) = match ty.split_once('[') {
            Some((b, n)) => (b, n.trim_end_matches(']').parse::<usize>().unwrap()),
            None => (ty, 1),
        };
        len += count
            * match base {
                "u8" | "flag" => 1,
                "u16" => 2,
                "u32" | "i32" => 4,
                "u64" => 8,
                "u128" => 16,
                "text" => {
                    text = true;
                    2
                }
                other => panic!("type {other}"),
            };
    }
    (len, text)
}

/// The offset of `field` in `section` inline table.
pub fn offset(t: &BTreeMap<(String, String), String>, section: &str, field: &str) -> usize {
    let v = get(t, section, field);
    let at = v.split("offset = ").nth(1).unwrap();
    at.split(',').next().unwrap().trim().parse().unwrap()
}

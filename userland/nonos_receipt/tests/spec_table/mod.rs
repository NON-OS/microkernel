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
//! abi/receipt_chain.toml as `key = value` pairs under their `[section]`,
//! and the pieces of its inline tables the tests compare.

use std::collections::BTreeMap;

const SPEC: &str = include_str!("../../../../abi/receipt_chain.toml");

pub type Table = BTreeMap<(String, String), String>;

/// Every `key = value` under its `[section]`. A value that spans lines,
/// an array, is kept whole up to its closing bracket.
pub fn table() -> Table {
    let (mut section, mut out) = (String::new(), BTreeMap::new());
    let mut open: Option<(String, String)> = None;
    for line in SPEC.lines().map(str::trim) {
        if let Some((key, mut v)) = open.take() {
            v.push_str(line);
            v.push(' ');
            match line.starts_with(']') {
                true => drop(out.insert((section.clone(), key), v)),
                false => open = Some((key, v)),
            }
            continue;
        }
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.to_string();
        } else if let Some((k, v)) = line.split_once(" = ") {
            let (k, v) = (k.trim().to_string(), v.trim().to_string());
            match v == "[" {
                true => open = Some((k, String::new())),
                false => drop(out.insert((section.clone(), k), v.trim_matches('"').to_string())),
            }
        }
    }
    out
}

pub fn get(t: &Table, section: &str, key: &str) -> String {
    t.get(&(section.to_string(), key.to_string()))
        .unwrap_or_else(|| panic!("{section}.{key}"))
        .clone()
}

pub fn number(v: &str) -> u64 {
    v.parse().unwrap_or_else(|_| panic!("not a number: {v}"))
}

/// `key = value` of an inline table such as `{offset = 8, type = "u16"}`.
pub fn inline(v: &str, key: &str) -> Option<String> {
    let at = v.find(&format!("{key} = "))? + key.len() + 3;
    let rest = &v[at..];
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    Some(rest[..end].trim().trim_matches('"').to_string())
}

/// Each `{name = ..., type = ..., ...}` of a fields array, as (name, type).
pub fn fields(v: &str) -> Vec<(String, String)> {
    v.split("{name = ")
        .skip(1)
        .map(|f| {
            let name = f.split('"').nth(1).unwrap().to_string();
            let ty = inline(f, "type").unwrap();
            (name, ty)
        })
        .collect()
}

/// The size of a fixed field type; None for a variable one.
pub fn size(ty: &str) -> Option<usize> {
    match ty {
        "u8" | "flag" => Some(1),
        "u16" => Some(2),
        "u32" => Some(4),
        "u64" => Some(8),
        t => t.strip_prefix("u8[")?.strip_suffix(']')?.parse().ok(),
    }
}

/// The `values = {0 = "...", 1 = "..."}` keys of a field.
pub fn values(v: &str, field: &str) -> Vec<u8> {
    let f = v.split("{name = ").find(|f| f.starts_with(&format!("\"{field}\""))).unwrap();
    let set = f.split("values = {").nth(1).unwrap().split('}').next().unwrap();
    set.split(',').map(|kv| kv.split('=').next().unwrap().trim().parse().unwrap()).collect()
}

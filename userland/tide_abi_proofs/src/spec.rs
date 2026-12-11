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
//! abi/engine.toml, read with just enough TOML for its own shape: sections,
//! `key = integer`, and inline tables of offset, type and value.

const ENGINE_TOML: &str = include_str!("../../../abi/engine.toml");

pub struct Field {
    pub offset: usize,
    pub ty: String,
    pub value: Option<u64>,
}

fn int(text: &str) -> u64 {
    let t = text.trim().replace('_', "");
    match t.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).expect("a hex integer"),
        None => t.parse().expect("an integer"),
    }
}

/// The `key = value` lines of one section, comments dropped.
fn lines(section: &str) -> Vec<(String, String)> {
    let header = format!("[{section}]");
    let mut inside = section.is_empty();
    let mut out = Vec::new();
    for raw in ENGINE_TOML.lines() {
        let line = raw.split(" #").next().unwrap_or("").trim();
        if line.starts_with('[') {
            inside = line == header;
        } else if inside && !line.starts_with('#') {
            if let Some((k, v)) = line.split_once('=') {
                out.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
    }
    out
}

/// An integer key of a section; "" is the top level.
pub fn number(section: &str, key: &str) -> u64 {
    let (_, v) = lines(section)
        .into_iter()
        .find(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("[{section}] {key} missing"));
    int(&v)
}

/// A string key of a section, its quotes taken off.
pub fn text(section: &str, key: &str) -> String {
    let (_, v) = lines(section)
        .into_iter()
        .find(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("[{section}] {key} missing"));
    v.trim_matches('"').to_string()
}

/// Every integer key of a section, in file order.
pub fn numbers(section: &str) -> Vec<(String, u64)> {
    lines(section).into_iter().map(|(k, v)| (k, int(&v))).collect()
}

/// The fields of a layout section, in file order.
pub fn fields(section: &str) -> Vec<(String, Field)> {
    let mut out = Vec::new();
    for (name, v) in lines(section) {
        let Some(inner) = v.strip_prefix('{').and_then(|v| v.strip_suffix('}')) else {
            continue;
        };
        let mut field = Field { offset: usize::MAX, ty: String::new(), value: None };
        for part in inner.split(',') {
            let (k, v) = part.split_once('=').expect("key = value in an inline table");
            match k.trim() {
                "offset" => field.offset = int(v) as usize,
                "type" => field.ty = v.trim().trim_matches('"').to_string(),
                "value" => field.value = Some(int(v)),
                other => panic!("[{section}] {name}: unknown key {other}"),
            }
        }
        out.push((name, field));
    }
    out
}

/// The width of a field in bytes, from its type.
pub fn width(ty: &str) -> usize {
    match ty {
        "u16" => 2,
        "u32" | "i32" => 4,
        "u64" => 8,
        "[u8;32]" => 32,
        "receipt_v1" => 320,
        "inference_record_v1" => 408,
        other => panic!("no width for {other}"),
    }
}

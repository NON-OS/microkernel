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
//! Any bytes through the JSON reader under `JSON.parse`, mounted by path:
//! it never panics and always ends, and whatever it reads, written back out
//! and read again, is the same tree, so nothing it accepts is read two ways.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_browser/src/browser/js/interp/natives/json_tree.rs"]
mod json_tree;

use json_tree::{parse, Json};

/// `j` as JSON text: control characters, quotes and backslashes escaped.
fn write(j: &Json, out: &mut String) {
    match j {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Num(n) => out.push_str(&format!("{n:?}")),
        Json::Str(s) => {
            out.push('"');
            for c in s.chars() {
                match c {
                    '"' | '\\' => (out.push('\\'), out.push(c)).1,
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        Json::Array(items) => {
            out.push('[');
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(v, out);
            }
            out.push(']');
        }
        Json::Object(map) => {
            out.push('{');
            for (i, (k, v)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(&Json::Str(k.clone()), out);
                out.push(':');
                write(v, out);
            }
            out.push('}');
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let Some(j) = parse(data) else { return };
    let mut text = String::new();
    write(&j, &mut text);
    assert_eq!(parse(text.as_bytes()).as_ref(), Some(&j), "{text}");
});

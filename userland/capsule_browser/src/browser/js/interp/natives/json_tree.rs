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
//! JSON text read into a tree of its own, which knows nothing of the script
//! engine, so the reader can be proved and fuzzed alone. Depth, the items of
//! one array or object and the bytes of one string are bounded; any text
//! past them, or malformed anywhere, reads as nothing at all.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

pub const MAX_DEPTH: u32 = 32;
pub const MAX_ITEMS: usize = 4096;
pub const MAX_STRING: usize = 65_536;

/// One JSON value. An object's later key replaces an earlier one.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

/// The value at the start of `b`, after any whitespace. What follows it is
/// not read.
pub fn parse(b: &[u8]) -> Option<Json> {
    value(b, &mut 0, 0)
}

fn value(b: &[u8], pos: &mut usize, depth: u32) -> Option<Json> {
    if depth > MAX_DEPTH {
        return None;
    }
    skip_ws(b, pos);
    let c = *b.get(*pos)?;
    for (word, v) in
        [(&b"null"[..], Json::Null), (b"true", Json::Bool(true)), (b"false", Json::Bool(false))]
    {
        if b[*pos..].starts_with(word) {
            *pos += word.len();
            return Some(v);
        }
    }
    match c {
        b'"' => string(b, pos).map(Json::Str),
        b'[' => array(b, pos, depth),
        b'{' => object(b, pos, depth),
        _ => number(b, pos),
    }
}

/// After a value in a list: a comma steps on, `close` stays for the loop.
fn after_item(b: &[u8], pos: &mut usize, close: u8) -> Option<()> {
    skip_ws(b, pos);
    match *b.get(*pos)? {
        b',' => *pos += 1,
        c if c == close => {}
        _ => return None,
    }
    Some(())
}

fn array(b: &[u8], pos: &mut usize, depth: u32) -> Option<Json> {
    *pos += 1;
    let mut items = Vec::new();
    loop {
        skip_ws(b, pos);
        if *b.get(*pos)? == b']' {
            *pos += 1;
            return Some(Json::Array(items));
        }
        if items.len() >= MAX_ITEMS {
            return None;
        }
        items.push(value(b, pos, depth + 1)?);
        after_item(b, pos, b']')?;
    }
}

fn object(b: &[u8], pos: &mut usize, depth: u32) -> Option<Json> {
    *pos += 1;
    let mut map = BTreeMap::new();
    loop {
        skip_ws(b, pos);
        if *b.get(*pos)? == b'}' {
            *pos += 1;
            return Some(Json::Object(map));
        }
        if map.len() >= MAX_ITEMS {
            return None;
        }
        let Json::Str(key) = value(b, pos, depth + 1)? else { return None };
        skip_ws(b, pos);
        if *b.get(*pos)? != b':' {
            return None;
        }
        *pos += 1;
        map.insert(key, value(b, pos, depth + 1)?);
        after_item(b, pos, b'}')?;
    }
}

#[path = "json_leaf.rs"]
mod leaf;
use leaf::{number, skip_ws, string};

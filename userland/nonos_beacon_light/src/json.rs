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

//! The JSON a beacon node answers with, read one level at a time. A key is
//! matched only among the members of the object asked, never inside a
//! nested value, and a key named twice is refused: an update carries two
//! headers that both have a slot, and a duplicate could say two things.
//! Strings with an escape are refused; the light client data has none.

use alloc::vec::Vec;

use crate::json_scan::{trim, value_len};

/// More members or items than any light client object holds.
const MOST: usize = 1024;

/// The one value of `key` among the members of `obj`.
pub fn field<'a>(obj: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let mut found = None;
    for (k, v) in members(obj)? {
        if k == key {
            if found.is_some() {
                return None;
            }
            found = Some(v);
        }
    }
    found
}

/// The text of a string value, without its quotes.
pub fn string(value: &[u8]) -> Option<&[u8]> {
    value.strip_prefix(b"\"")?.strip_suffix(b"\"")
}

/// The values of an array, at most `most`.
pub fn items(arr: &[u8], most: usize) -> Option<Vec<&[u8]>> {
    let mut out = Vec::new();
    let mut rest = trim(trim(arr).strip_prefix(b"[")?);
    if let Some(after) = rest.strip_prefix(b"]") {
        return trim(after).is_empty().then_some(out);
    }
    loop {
        let len = value_len(rest)?;
        if out.len() >= most {
            return None;
        }
        out.push(rest.get(..len)?);
        rest = trim(rest.get(len..)?);
        match rest.split_first()? {
            (b',', after) => rest = trim(after),
            (b']', after) => return trim(after).is_empty().then_some(out),
            _ => return None,
        }
    }
}

fn members(obj: &[u8]) -> Option<Vec<(&[u8], &[u8])>> {
    let mut out = Vec::new();
    let mut rest = trim(trim(obj).strip_prefix(b"{")?);
    if let Some(after) = rest.strip_prefix(b"}") {
        return trim(after).is_empty().then_some(out);
    }
    loop {
        let key_len = value_len(rest)?;
        let key = string(rest.get(..key_len)?)?;
        rest = trim(trim(rest.get(key_len..)?).strip_prefix(b":")?);
        let len = value_len(rest)?;
        if out.len() >= MOST {
            return None;
        }
        out.push((key, rest.get(..len)?));
        rest = trim(rest.get(len..)?);
        match rest.split_first()? {
            (b',', after) => rest = trim(after),
            (b'}', after) => return trim(after).is_empty().then_some(out),
            _ => return None,
        }
    }
}

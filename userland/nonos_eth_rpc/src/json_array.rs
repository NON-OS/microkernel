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

//! The strings of a JSON array field, as bytes. Brackets are counted with
//! strings skipped, so a bracket inside a value never moves a boundary.
//! Only plain strings are taken: an escape, a nested value or more than
//! `most` entries refuses the array whole.

use alloc::vec::Vec;

/// The text inside `[...]` of `"key":[...]` in `obj`.
pub fn array_field<'a>(obj: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    let mut quoted = Vec::with_capacity(key.len().checked_add(3)?);
    quoted.push(b'"');
    quoted.extend_from_slice(key);
    quoted.extend_from_slice(b"\":");
    let at = obj.windows(quoted.len()).position(|w| w == quoted.as_slice())?;
    let rest = obj.get(at.checked_add(quoted.len())?..)?;
    let open = rest.iter().position(|&b| !b.is_ascii_whitespace())?;
    if rest.get(open) != Some(&b'[') {
        return None;
    }
    let body = rest.get(open.checked_add(1)?..)?;
    let (mut depth, mut in_string) = (1usize, false);
    for (i, &b) in body.iter().enumerate() {
        match (in_string, b) {
            (true, b'"') => in_string = false,
            (true, b'\\') => return None,
            (true, _) => {}
            (false, b'"') => in_string = true,
            (false, b'[') => depth = depth.checked_add(1)?,
            (false, b']') if depth == 1 => return body.get(..i),
            (false, b']') => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}

/// The strings of an array body, each without its quotes; at most `most`.
pub fn array_strings(body: &[u8], most: usize) -> Option<Vec<&[u8]>> {
    let mut out = Vec::new();
    let mut rest = body;
    loop {
        rest = trim(rest);
        if rest.is_empty() {
            return Some(out);
        }
        let inner = rest.strip_prefix(b"\"")?;
        let end = inner.iter().position(|&b| b == b'"')?;
        let text = inner.get(..end)?;
        if text.contains(&b'\\') || out.len() >= most {
            return None;
        }
        out.push(text);
        rest = trim(inner.get(end.checked_add(1)?..)?);
        match rest.split_first() {
            None => return Some(out),
            Some((b',', after)) => rest = after,
            Some(_) => return None,
        }
    }
}

fn trim(b: &[u8]) -> &[u8] {
    let start = b.iter().position(|c| !c.is_ascii_whitespace()).unwrap_or(b.len());
    b.get(start..).unwrap_or(&[])
}

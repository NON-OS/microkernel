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

//! Where a JSON value ends, read without building it.

/// The length of the value `b` starts with.
pub fn value_len(b: &[u8]) -> Option<usize> {
    match b.first()? {
        b'"' => {
            let end = b.get(1..)?.iter().position(|&c| c == b'"' || c == b'\\')?;
            (b.get(end.checked_add(1)?)? == &b'"').then_some(end.checked_add(2)?)
        }
        b'{' | b'[' => container_len(b),
        _ => {
            let len = b
                .iter()
                .position(|c| !(c.is_ascii_alphanumeric() || *c == b'-'))
                .unwrap_or(b.len());
            (len > 0).then_some(len)
        }
    }
}

/// The length of the object or array `b` starts with, strings skipped.
/// Which bracket closes which is checked when the value itself is read.
fn container_len(b: &[u8]) -> Option<usize> {
    let (mut depth, mut in_string) = (0usize, false);
    for (i, &c) in b.iter().enumerate() {
        match (in_string, c) {
            (true, b'"') => in_string = false,
            (true, b'\\') => return None,
            (true, _) => {}
            (false, b'"') => in_string = true,
            (false, b'{' | b'[') => depth = depth.checked_add(1)?,
            (false, b'}' | b']') => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return i.checked_add(1);
                }
            }
            _ => {}
        }
    }
    None
}

pub fn trim(b: &[u8]) -> &[u8] {
    let start = b.iter().position(|c| !c.is_ascii_whitespace()).unwrap_or(b.len());
    let end =
        b.iter().rposition(|c| !c.is_ascii_whitespace()).map_or(start, |e| e.saturating_add(1));
    b.get(start..end.max(start)).unwrap_or(&[])
}

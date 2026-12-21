// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The path of an entry: relative, components neither empty, `.` nor
//! `..`, printable ASCII with no `/` inside a component, NUL padded.

use crate::layout::PATH_LEN;

/// The path in a NUL padded field, or None when it breaks a rule.
pub(crate) fn from_field(field: &[u8]) -> Option<&str> {
    let len = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    let (text, pad) = field.split_at(len);
    if pad.iter().any(|&b| b != 0) || !valid(text) {
        return None;
    }
    core::str::from_utf8(text).ok()
}

/// Whether `text` is a path an entry may hold.
pub(crate) fn valid(text: &[u8]) -> bool {
    !text.is_empty()
        && text.len() <= PATH_LEN
        && text.iter().all(|b| (0x20..=0x7e).contains(b))
        && text.split(|&b| b == b'/').all(|c| !c.is_empty() && c != b"." && c != b"..")
}

/// The directory that holds `path`, None at the root.
pub(crate) fn parent(path: &str) -> Option<&str> {
    path.rsplit_once('/').map(|(dir, _)| dir)
}

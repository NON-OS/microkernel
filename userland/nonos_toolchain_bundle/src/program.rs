// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The program name of a release table row. The kernel makes a service,
//! a reply, child pairs, a namespace, a tree and a store stem of it, so the
//! rule is narrower than a bundle name: no `.` or `_`, at most 24 bytes.

use crate::layout::NAME_LEN;

/// The longest program name, which leaves room in a 32-byte field.
pub const PROGRAM_MAX: usize = 24;

/// Lowercase letters, digits and `-`, starting with a letter, 1 to 24 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program {
    field: [u8; NAME_LEN],
    len: usize,
}

impl Program {
    /// The program name in `text`, or none when it breaks the rule.
    #[must_use]
    pub fn parse(text: &str) -> Option<Program> {
        let bytes = text.as_bytes();
        let starts = bytes.first().is_some_and(u8::is_ascii_lowercase);
        let rest_ok =
            bytes.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-');
        if !starts || !rest_ok || bytes.len() > PROGRAM_MAX {
            return None;
        }
        let mut field = [0u8; NAME_LEN];
        field.get_mut(..bytes.len())?.copy_from_slice(bytes);
        Some(Program { field, len: bytes.len() })
    }

    /// The program name in a NUL padded field, or none.
    pub(crate) fn from_field(field: &[u8]) -> Option<Program> {
        let len = field.iter().position(|&b| b == 0).unwrap_or(field.len());
        let (text, pad) = field.split_at(len);
        if pad.iter().any(|&b| b != 0) {
            return None;
        }
        core::str::from_utf8(text).ok().and_then(Program::parse)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        // parse admitted ASCII alone, so the fallback is never taken.
        self.field.get(..self.len).and_then(|b| core::str::from_utf8(b).ok()).unwrap_or("")
    }

    pub(crate) fn field(&self) -> &[u8; NAME_LEN] {
        &self.field
    }
}

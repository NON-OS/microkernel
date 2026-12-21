// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The name of a bundle: what `tool.toolchains` pins, what a part names,
//! and the directory vfs serves it as under `/toolchains`.

use crate::error::BundleError;
use crate::layout::NAME_LEN;

/// Lowercase letters, digits, `.`, `-` and `_`, starting with a letter
/// or digit, at most 32 bytes: one path component that climbs nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Name {
    field: [u8; NAME_LEN],
    len: usize,
}

impl Name {
    /// The name in `text`, or a refusal.
    ///
    /// # Errors
    ///
    /// `BundleError::Name` when `text` breaks the rule above.
    pub fn parse(text: &str) -> Result<Name, BundleError> {
        let bytes = text.as_bytes();
        let starts = bytes.first().is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        let rest_ok = bytes.iter().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
        });
        if !starts || !rest_ok || bytes.len() > NAME_LEN {
            return Err(BundleError::Name);
        }
        let mut field = [0u8; NAME_LEN];
        field[..bytes.len()].copy_from_slice(bytes);
        Ok(Name { field, len: bytes.len() })
    }

    /// The name in a NUL padded field, or a refusal.
    pub(crate) fn from_field(field: &[u8]) -> Result<Name, BundleError> {
        let len = field.iter().position(|&b| b == 0).unwrap_or(field.len());
        let (text, pad) = field.split_at(len);
        if pad.iter().any(|&b| b != 0) {
            return Err(BundleError::Name);
        }
        core::str::from_utf8(text).map_err(|_| BundleError::Name).and_then(Name::parse)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        // parse admitted ASCII alone, so the fallback is never taken.
        core::str::from_utf8(&self.field[..self.len]).unwrap_or("")
    }

    pub(crate) fn field(&self) -> &[u8; NAME_LEN] {
        &self.field
    }
}

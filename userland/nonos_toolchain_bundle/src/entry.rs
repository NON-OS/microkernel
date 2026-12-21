// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One entry of the table, decoded and checked on its own: its path, its
//! kind and mode together, the root a part names, and the zeros the
//! layout keeps.

use crate::error::BundleError;
use crate::layout::{
    Kind, Mode, ENTRY_LEN, KIND_AT, LEN_AT, MODE_AT, OFFSET_AT, PATH_LEN, ROOT_AT, ROOT_END,
};
use crate::{name::Name, path};

/// One entry, as the table holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    pub path: &'a str,
    pub kind: Kind,
    pub mode: Mode,
    /// From the start of the bundle; 0 for a directory or a part.
    pub offset: u64,
    pub len: u64,
    /// The root of the bundle a part names; zero for any other kind.
    pub root: [u8; 32],
}

/// The entry in the `ENTRY_LEN` bytes `raw`, the `i`th of its table.
pub(crate) fn decode(raw: &[u8], i: u32) -> Result<Entry<'_>, BundleError> {
    let raw: &[u8; ENTRY_LEN] = raw.try_into().map_err(|_| BundleError::Short)?;
    let word = |at: usize| u32::from_le_bytes([raw[at], raw[at + 1], raw[at + 2], raw[at + 3]]);
    let long = |at: usize| {
        let mut b = [0u8; 8];
        b.copy_from_slice(&raw[at..at + 8]);
        u64::from_le_bytes(b)
    };
    if raw[ROOT_END..].iter().any(|&b| b != 0) {
        return Err(BundleError::Reserved(i));
    }
    let path = path::from_field(&raw[..PATH_LEN]).ok_or(BundleError::Path(i))?;
    let kind = Kind::from_word(word(KIND_AT)).ok_or(BundleError::Kind(i))?;
    let mode = Mode::from_word(word(MODE_AT)).ok_or(BundleError::Kind(i))?;
    let (offset, len) = (long(OFFSET_AT), long(LEN_AT));
    let mut root = [0u8; 32];
    root.copy_from_slice(&raw[ROOT_AT..ROOT_END]);
    let rooted = root != [0u8; 32];
    let fits = match kind {
        Kind::File => mode != Mode::Directory && !rooted,
        Kind::Directory => mode == Mode::Directory && offset == 0 && len == 0 && !rooted,
        Kind::Part => mode == Mode::Directory && offset == 0 && len == 0,
    };
    if !fits {
        return Err(BundleError::Kind(i));
    }
    if kind == Kind::Part && (!rooted || Name::parse(path).is_err()) {
        return Err(BundleError::Part(i));
    }
    Ok(Entry { path, kind, mode, offset, len, root })
}

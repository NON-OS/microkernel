// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A bundle written from its items, then read back by the one parser and
//! every chunk checked, so the writer can never make a bundle the readers
//! refuse.

use alloc::vec::Vec;

use crate::chunk_hash::chunk_hash;
use crate::error::BundleError;
use crate::header::align;
use crate::layout::{
    Kind, Mode, CHUNK, ENTRY_LEN, HEADER_LEN, KIND_AT, LEN_AT, MAGIC, MODE_AT, OFFSET_AT, PATH_LEN,
    ROOT_AT, VERSION,
};
use crate::name::Name;
use crate::record::Record;

/// One thing a bundle holds: a file with its bytes, a directory, or a part.
#[derive(Clone, Copy, Debug)]
pub struct Item<'a> {
    pub path: &'a str,
    pub kind: Kind,
    pub mode: Mode,
    /// Empty for a directory or a part.
    pub bytes: &'a [u8],
    /// The root of the bundle a part names; zero for any other kind.
    pub root: [u8; 32],
}

/// The bundle `name` holding `items`, in path order whatever their order,
/// and its record.
///
/// # Errors
///
/// The refusal the parser gives the bundle these items make: a bad path, a
/// missing parent directory, two items of one path, or a kind and mode
/// apart.
pub fn write(name: &str, items: &[Item<'_>]) -> Result<(Vec<u8>, Record), BundleError> {
    let name = Name::parse(name)?;
    let mut order: Vec<&Item<'_>> = items.iter().collect();
    order.sort_by(|a, b| a.path.cmp(b.path));
    let count = u32::try_from(order.len()).map_err(|_| BundleError::Count(u32::MAX))?;
    let table = HEADER_LEN + order.len() * ENTRY_LEN;
    let table64 = u64::try_from(table).map_err(|_| BundleError::Count(count))?;

    let mut cursor = align(table64).ok_or(BundleError::Payload(0))?;
    let mut body_len = table64;
    let mut entries = Vec::with_capacity(table);
    for (i, item) in order.iter().enumerate() {
        let at = u32::try_from(i).map_err(|_| BundleError::Count(count))?;
        let path = item.path.as_bytes();
        if path.len() > PATH_LEN || path.contains(&0) {
            return Err(BundleError::Path(at));
        }
        let (offset, len) = match item.kind {
            Kind::File => {
                let len = u64::try_from(item.bytes.len()).map_err(|_| BundleError::Payload(at))?;
                let here = cursor;
                body_len = here.checked_add(len).ok_or(BundleError::Payload(at))?;
                cursor = align(body_len).ok_or(BundleError::Payload(at))?;
                (here, len)
            }
            Kind::Directory | Kind::Part if item.bytes.is_empty() => (0, 0),
            Kind::Directory | Kind::Part => return Err(BundleError::Kind(at)),
        };
        let mut entry = [0u8; ENTRY_LEN];
        entry[..path.len()].copy_from_slice(path);
        entry[MODE_AT..MODE_AT + 4].copy_from_slice(&item.mode.word().to_le_bytes());
        entry[KIND_AT..KIND_AT + 4].copy_from_slice(&item.kind.word().to_le_bytes());
        entry[OFFSET_AT..OFFSET_AT + 8].copy_from_slice(&offset.to_le_bytes());
        entry[LEN_AT..LEN_AT + 8].copy_from_slice(&len.to_le_bytes());
        entry[ROOT_AT..ROOT_AT + 32].copy_from_slice(&item.root);
        entries.extend_from_slice(&entry);
    }

    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&table64.to_le_bytes());
    out.extend_from_slice(&body_len.to_le_bytes());
    out.extend_from_slice(name.field());
    out.resize(HEADER_LEN, 0);
    out.extend_from_slice(&entries);
    let at = |offset: u64| usize::try_from(offset).map_err(|_| BundleError::Payload(0));
    for item in order.iter().filter(|item| item.kind == Kind::File) {
        let offset =
            u64::try_from(out.len()).ok().and_then(align).ok_or(BundleError::Payload(0))?;
        out.resize(at(offset)?, 0);
        out.extend_from_slice(item.bytes);
    }
    out.resize(at(body_len)?, 0);
    let hashes = align(body_len).ok_or(BundleError::BodyLength(body_len))?;
    let chunks: Vec<[u8; 32]> = out.chunks(at(CHUNK)?).map(chunk_hash).collect();
    out.resize(at(hashes)?, 0);
    for h in &chunks {
        out.extend_from_slice(h);
    }
    let record = Record::of(&out)?;
    Ok((out, record))
}

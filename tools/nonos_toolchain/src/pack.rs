// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A tree into a bundle, held to its budget, and what the build records of
//! it: the record the kernel bakes, the entry count and the longest path.

use nonos_toolchain_bundle::{write, Index, Item, Kind, Mode, Record};

use crate::error::PackError;
use crate::tree::Leaf;

/// Entries named in a refusal past the budget.
const LARGEST: usize = 10;

/// A bundle this bundle names as a part: its name and its root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub root: [u8; 32],
}

impl Part {
    /// The part in `NAME=ROOT`, the root as 64 hex digits.
    ///
    /// # Errors
    ///
    /// `PackError::Part` when `arg` is not of that form.
    pub fn parse(arg: &str) -> Result<Part, PackError> {
        let refused = || PackError::Part(arg.to_owned());
        let (name, hex) = arg.split_once('=').ok_or_else(refused)?;
        let hex = hex.as_bytes();
        if hex.len() != 64 {
            return Err(refused());
        }
        let mut root = [0u8; 32];
        for (byte, pair) in root.iter_mut().zip(hex.chunks(2)) {
            let text = core::str::from_utf8(pair).map_err(|_| refused())?;
            *byte = u8::from_str_radix(text, 16).map_err(|_| refused())?;
        }
        Ok(Part { name: name.to_owned(), root })
    }
}

/// A packed bundle and what the build records of it.
pub struct Packed {
    pub file: Vec<u8>,
    pub record: Record,
    pub entries: u32,
    pub longest: usize,
}

/// The bundle `name` of `leaves` and `parts`, no longer than `budget`.
///
/// # Errors
///
/// `PackError::Bundle` for a tree the format refuses, or
/// `PackError::OverBudget` naming the size and the largest entries.
pub fn pack(name: &str, leaves: &[Leaf], parts: &[Part], budget: u64) -> Result<Packed, PackError> {
    let mut items: Vec<Item<'_>> = leaves
        .iter()
        .map(|l| Item { path: &l.path, kind: l.kind, mode: l.mode, bytes: &l.bytes, root: [0; 32] })
        .collect();
    items.extend(parts.iter().map(|p| Item {
        path: &p.name,
        kind: Kind::Part,
        mode: Mode::Directory,
        bytes: &[],
        root: p.root,
    }));
    let (file, record) = write(name, &items)?;
    let size = file.len() as u64;
    if size > budget {
        let mut largest: Vec<(String, u64)> = leaves
            .iter()
            .filter(|l| l.kind == Kind::File)
            .map(|l| (l.path.clone(), l.bytes.len() as u64))
            .collect();
        largest.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        largest.truncate(LARGEST);
        return Err(PackError::OverBudget { size, budget, largest });
    }
    let index = Index::parse(&file, record.body_len)?;
    let longest = (0..index.len()).filter_map(|i| index.get(i)).map(|e| e.path.len()).max();
    Ok(Packed { entries: index.len(), longest: longest.unwrap_or(0), file, record })
}

/// The root as 64 hex digits.
#[must_use]
pub fn hex(root: &[u8; 32]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    root.iter()
        .flat_map(|b| [DIGITS[usize::from(b >> 4)], DIGITS[usize::from(b & 15)]])
        .map(char::from)
        .collect()
}

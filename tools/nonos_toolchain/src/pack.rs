// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A tree into a bundle, held to its budget, and what the build records of
//! it: the record the kernel bakes, the entry count and the longest path.

use nonos_toolchain_bundle::{meet, write, Given, Index, Item, Kind, Mode, Record};

use crate::error::PackError;
use crate::tree::Leaf;

/// Entries named in a refusal past the budget.
const LARGEST: usize = 10;

/// The longest path vfs opens: every path request gives its length in one
/// byte (`userland/capsule_vfs/src/server/handlers/open.rs:38`), and an
/// entry is served at `/toolchains/<name>/<path>`.
const SERVED_MAX: usize = 255;

/// A bundle this bundle names as a part: the file, checked whole, and its
/// record, whose name and root the part entry carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub file: Vec<u8>,
    pub record: Record,
}

impl Part {
    /// The part packed in `file`, every chunk checked.
    ///
    /// # Errors
    ///
    /// `PackError::Bundle` for a file that is no bundle.
    pub fn of(file: Vec<u8>) -> Result<Part, PackError> {
        let record = Record::of(&file)?;
        Ok(Part { file, record })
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
/// `PackError::Bundle` for a tree the format refuses, `PackError::Meet`
/// for a tree its parts cannot merge with, `PackError::Unpackable` for a
/// path of it or of a part that vfs could not open where it is served, or
/// `PackError::OverBudget` naming the size and the largest entries.
pub fn pack(name: &str, leaves: &[Leaf], parts: &[Part], budget: u64) -> Result<Packed, PackError> {
    let mut items: Vec<Item<'_>> = leaves
        .iter()
        .map(|l| Item { path: &l.path, kind: l.kind, mode: l.mode, bytes: &l.bytes, root: [0; 32] })
        .collect();
    items.extend(parts.iter().map(|p| Item {
        path: p.record.name.as_str(),
        kind: Kind::Part,
        mode: Mode::Directory,
        bytes: &[],
        root: p.record.root,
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
    let given = parts
        .iter()
        .map(|p| {
            Ok(Given { index: Index::parse(&p.file, p.record.body_len)?, root: p.record.root })
        })
        .collect::<Result<Vec<_>, PackError>>()?;
    meet(&index, &given)?;
    let parts_index = given.iter().map(|g| &g.index);
    if let Some(path) = std::iter::once(&index).chain(parts_index).find_map(|i| unopenable(name, i))
    {
        let served = format!("/toolchains/{name}/{path}");
        return Err(PackError::Unpackable(served, "past the 255 bytes of a vfs path"));
    }
    let longest = (0..index.len()).filter_map(|i| index.get(i)).map(|e| e.path.len()).max();
    Ok(Packed { entries: index.len(), longest: longest.unwrap_or(0), file, record })
}

/// The first path of `index` that vfs could not open under the bundle
/// `name`, at `/toolchains/<name>/<path>`.
fn unopenable<'a>(name: &str, index: &Index<'a>) -> Option<&'a str> {
    let above = "/toolchains/".len().saturating_add(name.len()).saturating_add(1);
    (0..index.len())
        .filter_map(|i| index.get(i))
        .map(|e| e.path)
        .find(|p| above.saturating_add(p.len()) > SERVED_MAX)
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

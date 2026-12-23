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

//! One word expanded to the paths it matches, component by component:
//! the components before the first pattern are taken as typed, each one
//! after is matched against the listing of every directory matched so
//! far, and all but the last must match a directory.

use alloc::vec;
use alloc::vec::Vec;

use super::budget::Budget;
use super::matcher::admits;
use super::pattern::{has_meta, literal, tokens};

/// The entries of a directory: each name, and whether it is a directory.
/// The directory is named as the word spells it, `""` for the working
/// one; a directory that cannot be read lists nothing, as in POSIX.
pub type Listed = Vec<(Vec<u8>, bool)>;

/// The paths `word` matches, sorted in byte order, or none when it holds
/// no pattern or matches nothing; the caller then keeps the word.
///
/// # Errors
/// `TOO_MANY_LISTED` when the pattern reads more entries than its bound.
pub fn expand_word(
    word: &[u8],
    list: &mut dyn FnMut(&[u8]) -> Listed,
    budget: &mut Budget,
) -> Result<Vec<Vec<u8>>, &'static [u8]> {
    let parts: Vec<&[u8]> = word.split(|&b| b == b'/').filter(|p| !p.is_empty()).collect();
    if !parts.iter().any(|p| has_meta(p)) {
        return Ok(Vec::new());
    }
    budget.next_word();
    let start = if word.first() == Some(&b'/') { vec![b'/'] } else { Vec::new() };
    let dirs_only = word.last() == Some(&b'/');
    let mut found = vec![start];
    let mut matching = false;
    for (k, part) in parts.iter().enumerate() {
        let at_end = k.saturating_add(1) == parts.len();
        let sep: &[u8] = if at_end && !dirs_only { b"" } else { b"/" };
        matching |= has_meta(part);
        // `.` and `..` are in every directory and in no listing.
        if !matching || matches!(*part, b"." | b"..") {
            let name = literal(part).unwrap_or_default();
            for p in &mut found {
                p.extend_from_slice(&[name.as_slice(), sep].concat());
            }
            continue;
        }
        found = step(&found, part, (sep, !at_end || dirs_only), list, budget)?;
        if found.is_empty() {
            return Ok(found);
        }
    }
    found.sort_unstable();
    found.dedup();
    Ok(found)
}

/// Each path of `found` that has an entry matching `part`, the entry put
/// after it with `sep`; only directories when `dirs`.
fn step(
    found: &[Vec<u8>],
    part: &[u8],
    (sep, dirs): (&[u8], bool),
    list: &mut dyn FnMut(&[u8]) -> Listed,
    budget: &mut Budget,
) -> Result<Vec<Vec<u8>>, &'static [u8]> {
    let toks = tokens(part);
    let mut next = Vec::new();
    for dir in found {
        let entries = list(dir);
        budget.read(entries.len())?;
        for (name, is_dir) in entries {
            if (is_dir || !dirs) && admits(&toks, &name) {
                next.push([dir.as_slice(), name.as_slice(), sep].concat());
            }
        }
    }
    Ok(next)
}

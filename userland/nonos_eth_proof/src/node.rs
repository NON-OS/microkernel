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

//! The three node kinds of a trie, each read into the next step of a walk:
//! where to go, or the value it ends at, or None where the key is absent.

use crate::error::ProofError;
use crate::nibbles::{nibble, HexPath, KEY_NIBBLES};
use crate::rlp::Item;

/// Where the walk goes next: a node named by hash, one held inline, or none.
pub(crate) enum Next<'a> {
    Hash([u8; 32]),
    Inline(&'a [u8]),
}

pub(crate) enum Step<'a> {
    Go(Next<'a>, usize),
    End(Option<&'a [u8]>),
}

/// A branch: the slot of the next nibble. A secure trie keys every value
/// by 64 nibbles, so no value sits in a branch and its 17th item is empty.
pub(crate) fn branch<'a>(
    items: &[Item<'a>; 17],
    key: &[u8; 32],
    depth: usize,
) -> Result<Step<'a>, ProofError> {
    if items.get(16).is_none_or(|v| v.list || !v.body.is_empty()) {
        return Err(ProofError::Node);
    }
    let slot = nibble(key, depth).ok_or(ProofError::Path)?;
    let child = items.get(usize::from(slot)).ok_or(ProofError::Node)?;
    let depth = depth.checked_add(1).ok_or(ProofError::Path)?;
    Ok(match reference(child)? {
        Some(next) => Step::Go(next, depth),
        None => Step::End(None),
    })
}

/// A leaf or an extension. A path that leaves the key shows it absent.
pub(crate) fn short<'a>(
    items: &[Item<'a>; 17],
    key: &[u8; 32],
    depth: usize,
) -> Result<Step<'a>, ProofError> {
    let [path, child, ..] = items;
    if path.list {
        return Err(ProofError::Node);
    }
    let path = HexPath::decode(path.body)?;
    let end = depth.checked_add(path.len()).ok_or(ProofError::Path)?;
    // A leaf ends at the last nibble; an extension passes one and stops short.
    let fits = if path.leaf { end == KEY_NIBBLES } else { !path.is_empty() && end < KEY_NIBBLES };
    if !fits {
        return Err(ProofError::Path);
    }
    if !path.matches(key, depth) {
        return Ok(Step::End(None));
    }
    if path.leaf {
        return match child.list || child.body.is_empty() {
            true => Err(ProofError::Value),
            false => Ok(Step::End(Some(child.body))),
        };
    }
    Ok(Step::Go(reference(child)?.ok_or(ProofError::Node)?, end))
}

/// A child reference: empty, a 32-byte hash, or a node under 32 bytes inline.
fn reference<'a>(child: &Item<'a>) -> Result<Option<Next<'a>>, ProofError> {
    match (child.list, child.body.len()) {
        (false, 0) => Ok(None),
        (false, 32) => Ok(Some(Next::Hash(child.body.try_into().map_err(|_| ProofError::Node)?))),
        (true, _) if child.raw.len() < 32 => Ok(Some(Next::Inline(child.raw))),
        _ => Err(ProofError::Node),
    }
}

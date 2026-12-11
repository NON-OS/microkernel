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

//! Reading the Apple device tree (ADT) iBoot hands its boot object.
//!
//! The ADT is not a flattened device tree. Each node is a header of two
//! little-endian u32s, its property count and its child count, then its
//! properties, then its children, each child a node laid out the same way.
//! A property is a 32-byte NUL-padded name, a u32 length whose top bit
//! marks a placeholder iBoot fills in (masked off here), and the value
//! padded to four bytes. The name of a node is its `name` property. The layout
//! is the one m1n1 and the Apple support of Linux read; none of their code is
//! used.
//!
//! The tree comes from firmware, so nothing in it is trusted: every offset
//! and length is checked against the blob, nesting is bounded, and a walk
//! stops at a fixed number of nodes. Reading never allocates.

/// Nesting deeper than this is refused; the trees of Apple are under twelve.
pub const MAX_DEPTH: usize = 32;
/// A walk visits at most this many nodes; the trees of Apple have about two
/// thousand.
pub const MAX_NODES: usize = 1 << 16;

pub(crate) const NAME_LEN: usize = 32;
pub(crate) const PROP_HEADER: usize = NAME_LEN + 4;
pub(crate) const NODE_HEADER: usize = 8;
pub(crate) const SIZE_MASK: u32 = 0x7fff_ffff;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdtError {
    /// A header or value runs past the end of the blob.
    Truncated,
    /// Nesting deeper than `MAX_DEPTH`, or more nodes than `MAX_NODES`.
    TooLarge,
    /// The value of a property is not the shape asked for.
    BadValue,
    /// An address does not translate through its parents' `ranges`.
    Untranslatable,
}

pub(crate) fn u32_at(blob: &[u8], at: usize) -> Result<u32, AdtError> {
    let bytes =
        blob.get(at..at.checked_add(4).ok_or(AdtError::Truncated)?).ok_or(AdtError::Truncated)?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn pad4(n: usize) -> Option<usize> {
    n.checked_add(3).map(|v| v & !3)
}

/// A whole tree, from the blob iBoot left in memory.
#[derive(Clone, Copy)]
pub struct Adt<'a> {
    blob: &'a [u8],
}

/// One node: where its header starts in the blob.
#[derive(Clone, Copy)]
pub struct Node<'a> {
    pub(crate) blob: &'a [u8],
    pub(crate) at: usize,
}

impl<'a> Adt<'a> {
    /// The tree in `blob`, checked whole before anything is read from it:
    /// every node and property in bounds, nesting and size within limits.
    pub fn new(blob: &'a [u8]) -> Result<Self, AdtError> {
        // Every header and value is checked against the blob as it is
        // walked, so a walk that finishes ends inside it.
        let mut visited = 0;
        node_end(blob, 0, 0, &mut visited)?;
        Ok(Self { blob })
    }

    pub fn root(&self) -> Node<'a> {
        Node { blob: self.blob, at: 0 }
    }

    /// The node at `path`, names separated by '/', from the root: "/arm-io/aic".
    pub fn path(&self, path: &str) -> Option<Node<'a>> {
        path.split('/')
            .filter(|s| !s.is_empty())
            .try_fold(self.root(), |node, name| node.child(name))
    }
}

/// Where the node starting at `at` ends, checking it and everything under it.
pub(crate) fn node_end(
    blob: &[u8],
    at: usize,
    depth: usize,
    visited: &mut usize,
) -> Result<usize, AdtError> {
    if depth > MAX_DEPTH {
        return Err(AdtError::TooLarge);
    }
    *visited += 1;
    if *visited > MAX_NODES {
        return Err(AdtError::TooLarge);
    }
    let props = u32_at(blob, at)? as usize;
    let children = u32_at(blob, at + 4)? as usize;
    let mut cursor = at.checked_add(NODE_HEADER).ok_or(AdtError::Truncated)?;
    for _ in 0..props {
        cursor = prop_end(blob, cursor)?;
    }
    for _ in 0..children {
        cursor = node_end(blob, cursor, depth + 1, visited)?;
    }
    Ok(cursor)
}

/// Where the property starting at `at` ends, its value in bounds.
pub(crate) fn prop_end(blob: &[u8], at: usize) -> Result<usize, AdtError> {
    let len =
        (u32_at(blob, at.checked_add(NAME_LEN).ok_or(AdtError::Truncated)?)? & SIZE_MASK) as usize;
    let value = at.checked_add(PROP_HEADER).ok_or(AdtError::Truncated)?;
    let end = value.checked_add(len).ok_or(AdtError::Truncated)?;
    if end > blob.len() {
        return Err(AdtError::Truncated);
    }
    pad4(end).ok_or(AdtError::Truncated)
}

/// One property: its name and its value, padding excluded.
#[derive(Clone, Copy)]
pub struct Prop<'a> {
    pub name: &'a [u8],
    pub value: &'a [u8],
}

pub use crate::adt_lineage::Lineage;

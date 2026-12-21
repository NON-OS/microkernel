// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Why a bundle was refused. Any one refusal refuses the whole bundle.

use core::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BundleError {
    /// Fewer bytes than the header and table need.
    Short,
    Magic,
    Version(u32),
    Count(u32),
    /// The table length is not the header and the entries.
    TableLength(u64),
    Name,
    /// The entry at this index breaks the path rules.
    Path(u32),
    /// The entry at this index is not after the one before it.
    Order(u32),
    /// The kind or mode of the entry at this index, or the two apart.
    Kind(u32),
    /// The payload of the entry at this index is outside the file, not on
    /// its boundary, or not after the payload before it.
    Payload(u32),
    /// The entry at this index has a parent that is no directory entry.
    Parent(u32),
    /// The part at this index has no root, no name for a path, or the
    /// name of its own bundle.
    Part(u32),
    /// Nonzero bytes where the layout keeps zeros.
    Reserved(u32),
    /// The body length stated, not where the last payload ends or not the
    /// length the reader expects.
    BodyLength(u64),
    /// More chunks than a body may hold.
    Chunks(u64),
    /// The chunk hashes do not make the root.
    Root,
    /// The chunk at this index does not match its hash.
    Chunk(u64),
}

impl fmt::Display for BundleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BundleError::Short => f.write_str("bundle: short"),
            BundleError::Magic => f.write_str("bundle: magic"),
            BundleError::Version(v) => write!(f, "bundle: version {v}"),
            BundleError::Count(n) => write!(f, "bundle: entry count {n}"),
            BundleError::TableLength(n) => write!(f, "bundle: table length {n}"),
            BundleError::Name => f.write_str("bundle: name"),
            BundleError::Path(i) => write!(f, "bundle: entry {i}: path"),
            BundleError::Order(i) => write!(f, "bundle: entry {i}: order"),
            BundleError::Kind(i) => write!(f, "bundle: entry {i}: kind or mode"),
            BundleError::Payload(i) => write!(f, "bundle: entry {i}: payload"),
            BundleError::Parent(i) => write!(f, "bundle: entry {i}: no parent"),
            BundleError::Part(i) => write!(f, "bundle: entry {i}: part"),
            BundleError::Reserved(i) => write!(f, "bundle: entry {i}: reserved bytes"),
            BundleError::BodyLength(n) => write!(f, "bundle: body length {n}"),
            BundleError::Chunks(n) => write!(f, "bundle: chunk count {n}"),
            BundleError::Root => f.write_str("bundle: root"),
            BundleError::Chunk(i) => write!(f, "bundle: chunk {i}"),
        }
    }
}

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

/// Why a manifest line does not parse. `line` counts from one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestError {
    /// No space between the name and the digest.
    NoSpace { line: usize },
    /// An empty name, or one with a byte outside a-z, 0-9, '_', '-', '.'.
    BadName { line: usize },
    NameTooLong { line: usize },
    /// Not 64 lowercase hex digits.
    BadDigest { line: usize },
    /// Text after the digest.
    TrailingText { line: usize },
    /// The same name twice.
    Duplicate { line: usize },
    /// More entries than ENTRIES_MAX.
    TooMany { line: usize },
}

/// Why a blob is not loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirmwareRefusal {
    EmptyBlob,
    /// No manifest entry has this name.
    NotOnManifest,
    /// The name is on the manifest, with another digest.
    DigestMismatch { want: [u8; 32], got: [u8; 32] },
}

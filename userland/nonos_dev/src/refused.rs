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

//! Why a manifest is refused, and on which line, so the person reads where
//! to look and what to change.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Larger than MAX_MANIFEST, or not UTF-8.
    TooLarge,
    /// A line that is not `key: value`.
    NotAField,
    /// A key the manifest does not have.
    UnknownKey,
    /// A key given twice.
    Twice,
    /// A name that is not 1 to NAME_MAX lower-case letters, digits or `-`.
    BadName,
    /// A language other than rust, c, go or python.
    UnknownLanguage,
    /// A phrase words.rs does not have.
    UnknownWords,
    /// A phrase named twice, or both needed and asked for.
    Repeated,
    /// No name, no language, or needs without `run`.
    Missing,
}

/// A refusal: why, and the line (from 1) it is about; 0 for the whole file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    pub why: Why,
    pub line: usize,
}

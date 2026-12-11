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

impl Why {
    /// The reason in a few plain words, for the person reading the console.
    pub fn says(self) -> &'static str {
        match self {
            Why::TooLarge => "it is too large, or not UTF-8",
            Why::NotAField => "a line is not `key: value`",
            Why::UnknownKey => "a key is not name, language, needs or may ask for",
            Why::Twice => "a key is given twice",
            Why::BadName => "the name is not 1 to 32 lower-case letters, digits or -",
            Why::UnknownLanguage => "the language is not rust, c, go or python",
            Why::UnknownWords => "a phrase is not one userland/nonos_dev/src/words.rs lists",
            Why::Repeated => "a phrase is named twice, or both needed and asked for",
            Why::Missing => "the name or the language is missing, or needs leaves out run",
        }
    }
}

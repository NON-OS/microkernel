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

//! Why a record is not a review, in the words a person reads.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// Shorter than its head, or not the length its head names.
    Length,
    Magic,
    Version,
    Reserved,
    Stars,
    /// The release named as zero: no package names it.
    Release,
    /// Written at zero, or in or after the year 2100.
    Time,
    /// No listing id, past 128 bytes, or a byte an id may not hold.
    Listing,
    /// Not UTF-8, past 1024 bytes, or a character that hides or reorders words.
    Text,
    /// The signature is not the review key over these bytes.
    Signature,
}

impl Refused {
    pub fn said(self) -> &'static str {
        match self {
            Refused::Length => {
                "The review is cut short or has bytes past its end; it was not kept."
            }
            Refused::Magic => "This is not a review record; it was not kept.",
            Refused::Version => {
                "The review is of a version this system does not read; it was not kept."
            }
            Refused::Reserved => "The review sets bytes that must be zero; it was not kept.",
            Refused::Stars => {
                "A review gives one to five stars; this one does not, so it was not kept."
            }
            Refused::Release => "The review names no release of the app; it was not kept.",
            Refused::Time => {
                "The review names no time it was written, or a time after 2099; it was not kept."
            }
            Refused::Listing => {
                "The review does not name an app as the market names one; it was not kept."
            }
            Refused::Text => {
                "The review text is too long, or could hide or reorder words; it was not kept."
            }
            Refused::Signature => "The review is not signed by the key it names; it was not kept.",
        }
    }
}

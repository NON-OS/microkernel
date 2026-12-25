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

//! A face from outside the toolkit (a page's web font, a file a person
//! opened), or the built-in face where that data is not a font. Truncated,
//! oversized or looping tables are refused by the parser; this keeps the
//! refusal plain, so text is still drawn and only its face changes.

use ab_glyph::FontRef;

use super::face::builtin_face;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FaceFrom {
    /// The given data parsed as a face, and is drawn in.
    Given,
    /// It did not; the built-in face stands in for it.
    Builtin,
}

/* The face to draw `data` in: the data itself when it parses (the parser
 * refuses a face of no glyphs), the built-in regular (or mono) face
 * otherwise. None only when
 * the built-in face is missing too. The face is known to the glyph cache by
 * the address of `data`: whoever frees it calls `clear_glyph_cache` first. */
pub fn face_or_builtin(data: &[u8], mono: bool) -> Option<(FontRef<'_>, FaceFrom)> {
    match FontRef::try_from_slice(data) {
        Ok(f) => Some((f, FaceFrom::Given)),
        Err(_) => builtin_face(mono, false).map(|f| (f.clone(), FaceFrom::Builtin)),
    }
}

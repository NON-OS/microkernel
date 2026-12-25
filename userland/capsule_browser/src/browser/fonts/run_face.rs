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

use nonos_toolkit::font::fallback::{fallback_face, has_glyph};
use nonos_toolkit::font::ttf::{self, FontRef};

use super::registry::{with_face, with_weighted};
use super::text::BOLD_KEY;

/* Run `f` on the run's face: the family's bold cut, its regular one (set to
 * the key's weight if variable), then the built-in face; true when it
 * carries the weight itself. */
pub(super) fn with_run_face<R>(
    key: u32,
    mono: bool,
    bold: bool,
    mut f: impl FnMut(&FontRef) -> R,
) -> Option<(R, bool)> {
    if bold {
        if let Some(r) = with_face(key | BOLD_KEY, &mut f) {
            return Some((r, true));
        }
    }
    if let Some((r, own)) = with_weighted(key, &mut f) {
        return Some((r, own && bold));
    }
    ttf::builtin_face(mono, bold).map(|face| (f(face), bold && !mono))
}

/// Call `f(face, piece, primary)` on each piece of `text` drawn in one face:
/// the run's face `primary`, else a fallback face with the glyph, else the
/// built-in one. Measure and draw walk the same pieces, so widths agree.
/// Whether the run's face carries a bold weight itself; None with no face.
pub(super) fn with_pieces(
    key: u32,
    mono: bool,
    bold: bool,
    text: &str,
    mut f: impl FnMut(&FontRef, &str, &FontRef),
) -> Option<bool> {
    let walk = |primary: &FontRef| {
        /* Text of printable ASCII in a built-in face is one piece in that
         * face: the built-in faces draw every such character (proved by
         * fallback_tests), so asking each one is skipped. */
        if builtin_ascii(primary, mono, bold, text) {
            f(primary, text, primary);
            return;
        }
        let face_of = |ch: char| match has_glyph(primary, ch) {
            true => None,
            false => fallback_face(ch).or(ttf::builtin_face(mono, bold)),
        };
        let mut start = 0;
        let mut cur: Option<&FontRef> = None;
        for (i, ch) in text.char_indices() {
            let face = face_of(ch);
            if face.map(|p| p as *const FontRef) != cur.map(|p| p as *const FontRef) {
                if i > start {
                    f(cur.unwrap_or(primary), &text[start..i], primary);
                }
                (start, cur) = (i, face);
            }
        }
        if start < text.len() {
            f(cur.unwrap_or(primary), &text[start..], primary);
        }
    };
    with_run_face(key, mono, bold, walk).map(|((), real_bold)| real_bold)
}

/// The printable ASCII characters, each of which every built-in face
/// draws itself.
const PRINTABLE: core::ops::RangeInclusive<u8> = 0x20..=0x7e;

/* Whether `text`, not empty, is all printable ASCII and `primary` is the
 * built-in face for `mono` and `bold`. */
fn builtin_ascii(primary: &FontRef, mono: bool, bold: bool, text: &str) -> bool {
    !text.is_empty()
        && ttf::builtin_face(mono, bold).is_some_and(|b| core::ptr::eq(b, primary))
        && text.bytes().all(|b| PRINTABLE.contains(&b))
}

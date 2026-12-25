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

/* The glyph id a face gives a character, remembered. A face answers from
 * its cmap by a binary search, and text asks again for every character it
 * measures and draws, and asks two faces when it falls back, so the same
 * few characters are looked up thousands of times before the first frame.
 * The answer depends only on the face data and the character, so a slot
 * holds the face by the address and length of its data, as the glyph cache
 * does, and is forgotten with that cache. */

use ab_glyph::{Font, GlyphId};
use spin::Mutex;

const SLOTS: usize = 1024;

#[derive(Clone, Copy)]
struct Slot {
    face: usize,
    len: usize,
    ch: u32,
    id: u16,
}

const EMPTY: Slot = Slot { face: 0, len: 0, ch: 0, id: 0 };

static IDS: Mutex<[Slot; SLOTS]> = Mutex::new([EMPTY; SLOTS]);

/// The glyph id `f` has for `ch`, the same as `f.glyph_id(ch)`.
pub(super) fn id_of<F: Font>(f: &F, ch: char) -> GlyphId {
    let d = f.font_data();
    let (face, len, c) = (d.as_ptr() as usize, d.len(), ch as u32);
    let mix = (face as u32 ^ c.wrapping_mul(0x9E37_79B1)).wrapping_mul(0x85EB_CA6B);
    let at = (mix >> 22) as usize % SLOTS;
    let mut ids = IDS.lock();
    let s = ids[at];
    if s.len != 0 && s.face == face && s.len == len && s.ch == c {
        return GlyphId(s.id);
    }
    let id = f.glyph_id(ch);
    ids[at] = Slot { face, len, ch: c, id: id.0 };
    id
}

/// Forget every remembered id, with the glyph cache.
pub(super) fn clear() {
    *IDS.lock() = [EMPTY; SLOTS];
}

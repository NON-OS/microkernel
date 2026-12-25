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

use alloc::vec::Vec;

use ab_glyph::{Font, GlyphId, ScaleFont};
use spin::Mutex;

use super::lookups::kern_lookups;
use super::pair::pair_x;

/* Each face's kern subtables, found once and keyed like the glyph cache
 * by the address and length of the face's data; forgotten with the glyph
 * cache, whose clearing is when page faces are freed. */
const MAX_FACES: usize = 16;

/* Each face also remembers the kerning of the pairs it was asked for, in
 * font units: one pair walks every lookup's subtables and their coverage
 * and class tables, and text asks for the same pairs on every line. */
const PAIRS: usize = 512;

type Lookups = Vec<Vec<usize>>;

struct Kerns {
    lookups: Lookups,
    pairs: Vec<Option<(u32, i32)>>,
}

static FACES: Mutex<Vec<(usize, usize, Kerns)>> = Mutex::new(Vec::new());

/// The kerning between `a` and `b` in px: the face's GPOS kern lookups
/// when it has them (each lookup's first covering subtable, summed over
/// lookups), else its legacy kern table.
pub(in crate::font::ttf) fn kern_px<F: Font, S: ScaleFont<F>>(
    sf: &S,
    a: GlyphId,
    b: GlyphId,
) -> f32 {
    let d = sf.font().font_data();
    let key = (d.as_ptr() as usize, d.len());
    let mut faces = FACES.lock();
    let i = match faces.iter().position(|f| (f.0, f.1) == key) {
        Some(i) => i,
        None => {
            if faces.len() >= MAX_FACES {
                faces.remove(0);
            }
            let k = Kerns { lookups: kern_lookups(d), pairs: alloc::vec![None; PAIRS] };
            faces.push((key.0, key.1, k));
            faces.len() - 1
        }
    };
    let k = &mut faces[i].2;
    if k.lookups.is_empty() {
        drop(faces);
        return sf.kern(a, b);
    }
    let pair = (u32::from(a.0) << 16) | u32::from(b.0);
    let at = (pair.wrapping_mul(0x9E37_79B1) >> 23) as usize % PAIRS;
    let units = match k.pairs[at] {
        Some((p, u)) if p == pair => u,
        _ => {
            let u: i32 = k
                .lookups
                .iter()
                .filter_map(|subs| subs.iter().find_map(|&s| pair_x(d, s, a.0, b.0)))
                .map(i32::from)
                .sum();
            k.pairs[at] = Some((pair, u));
            u
        }
    };
    // Most pairs do not kern, and the scale is worked out from the face's
    // head table each time it is asked for.
    if units == 0 {
        return 0.0;
    }
    units as f32 * sf.h_scale_factor()
}

/// Forget every face's lookups, with the glyph cache.
pub(in crate::font::ttf) fn clear() {
    FACES.lock().clear();
}

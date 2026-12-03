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

use super::lookup_reads::{kern_lookup_indices, pair_subtables};
use super::read::{table, u16_at};

/* The most kerning a face may ask for. A font's GPOS can name 65,535
 * lookups from each of 65,535 'kern' features, and give each lookup 65,535
 * subtables, so a face of a few hundred kilobytes could ask for billions of
 * lookups at every glyph pair: a page's web font would hold the browser,
 * which measures text on its only thread. The fonts in the tree use at most
 * 3 lookups and 7 subtables; kerning past these bounds is dropped, never
 * the face. */
pub(super) const MAX_LOOKUPS: usize = 32;
const MAX_SUBTABLES: usize = 64;
/// Lookup indices read from 'kern' features, repeats included.
pub(super) const MAX_INDICES_READ: usize = 4096;

/// The pair-adjustment subtables of a face's GPOS 'kern' feature, grouped
/// by lookup in lookup order, as absolute offsets into the font data. A
/// lookup of type 9 (extension) is followed to the pair subtable it wraps.
/// Empty when the face has no GPOS or no kern feature.
pub(super) fn kern_lookups(d: &[u8]) -> Vec<Vec<usize>> {
    let Some(gpos) = table(d, b"GPOS") else { return Vec::new() };
    let mut picked: Vec<u16> = kern_lookup_indices(d, gpos).unwrap_or_default();
    picked.sort_unstable();
    let Some(list) = u16_at(d, gpos + 8).map(|o| gpos + o as usize) else { return Vec::new() };
    let mut left = MAX_SUBTABLES;
    let mut out = Vec::new();
    for &i in &picked {
        if left == 0 {
            break;
        }
        if let Some(subs) = pair_subtables(d, list, i, left).filter(|s| !s.is_empty()) {
            left -= subs.len();
            out.push(subs);
        }
    }
    out
}

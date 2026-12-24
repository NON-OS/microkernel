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
//! The toolkit's GPOS kerning readers (toolkit/src/font/ttf/gpos) over any
//! font bytes: the lookups a face's 'kern' features name, held to their
//! bounds, and the x advance each pair subtable gives a pair of glyphs. The
//! browser reaches them only once a face installs; here, and in the gpos
//! fuzz target, they are fed any bytes as a face.

#[path = "../../../toolkit/src/font/ttf/gpos/coverage.rs"]
mod coverage;
#[path = "../../../toolkit/src/font/ttf/gpos/lookup_reads.rs"]
mod lookup_reads;
#[path = "../../../toolkit/src/font/ttf/gpos/lookups.rs"]
mod lookups;
#[path = "../../../toolkit/src/font/ttf/gpos/pair.rs"]
mod pair;
#[path = "../../../toolkit/src/font/ttf/gpos/read.rs"]
mod read;

use alloc::vec::Vec;

/// The most lookups a face's kerning is read from.
pub const MAX_LOOKUPS: usize = lookups::MAX_LOOKUPS;
/// The most pair subtables, over every lookup.
pub const MAX_SUBTABLES: usize = 64;

/// The pair subtables of each 'kern' lookup of `font`, as kern_px finds them.
pub fn kern_lookups(font: &[u8]) -> Vec<Vec<usize>> {
    lookups::kern_lookups(font)
}

/// The kerning of `a` then `b` in font units, summed over the lookups as
/// kern_px sums it: each lookup's first subtable that covers the pair.
pub fn kern_units(font: &[u8], lookups: &[Vec<usize>], a: u16, b: u16) -> i32 {
    lookups
        .iter()
        .filter_map(|subs| subs.iter().find_map(|&s| pair::pair_x(font, s, a, b)))
        .map(i32::from)
        .sum()
}

#[cfg(test)]
mod tests;

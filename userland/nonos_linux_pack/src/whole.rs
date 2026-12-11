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

//! Whether pieces found in several packs make one whole: the rule a reader
//! holds them to before it serves any of the whole, pure so it is tested
//! on its own.

use alloc::vec::Vec;

use crate::piece::Piece;

/// The order `found`, each a piece and its length, go in to make one
/// whole: by number, every number of the count once, each starting where
/// the one before ended, all naming the same whole. None when they do not.
pub fn whole(found: &[(Piece, u64)]) -> Option<Vec<usize>> {
    let first = found.first()?.0;
    let mut order: Vec<usize> = (0..found.len()).collect();
    order.sort_by_key(|i| found[*i].0.number);
    if found.len() != usize::from(first.count) {
        return None;
    }
    let mut end = 0u64;
    for (want, i) in order.iter().enumerate() {
        let (p, len) = found[*i];
        let same = p.count == first.count && p.whole == first.whole && p.id == first.id;
        if !same || usize::from(p.number) != want || p.at != end || !p.holds(len) {
            return None;
        }
        end = p.at.checked_add(len)?;
    }
    (end == first.whole).then_some(order)
}

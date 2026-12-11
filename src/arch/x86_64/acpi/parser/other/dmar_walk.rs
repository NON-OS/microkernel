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

//! The remapping structures after the header of DMAR, each a whole one
//! inside the table. Pure, over the bytes of the table, so the host proofs feed it
//! hostile tables; the kernel had walked them by pointer to whatever length a
//! structure named.

use super::dmar_rmrr::RMRR_TYPE;

/// A 36-byte SDT header, the host address width, flags and ten reserved bytes.
pub const FIRST_STRUCTURE: usize = 48;

/// The kinds firmware lists after the RMRRs, ATSR, RHSA, ANDD and SATC in
/// that order, are 2 to 5 (the DMAR layout of VT-d, recalled, unverified).
const AFTER_RMRR_FIRST: u16 = 2;
const AFTER_RMRR_LAST: u16 = 5;

/// How a walk ended: cut short at a structure under four bytes or running past
/// the table, and whether a kind listed after the RMRRs came before that, so
/// the cut hid no RMRR.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Walked {
    pub cut_short: bool,
    pub past_rmrr: bool,
}

/// What a walk hands each whole structure to. A trait, not a closure, so
/// the walk stays inside what the extraction translates.
pub trait Each {
    fn each(&mut self, kind: u16, structure: &[u8]);
}

/// `each.each(kind, structure)` for every whole structure in order, until one
/// is not whole. Fewer than four bytes left, or only zeros (firmware pads a
/// table out to its length), is the end of the table.
pub fn walk_structures<E: Each>(table: &[u8], each: &mut E) -> Walked {
    let mut at = FIRST_STRUCTURE;
    let mut past_rmrr = false;
    while at <= table.len() && table.len() - at >= 4 {
        let kind = u16::from_le_bytes([table[at], table[at + 1]]);
        let length = u16::from_le_bytes([table[at + 2], table[at + 3]]) as usize;
        if length < 4 || length > table.len() - at {
            let mut padding = true;
            let mut j = at;
            while j < table.len() {
                padding = padding && table[j] == 0;
                j += 1;
            }
            return Walked { cut_short: !padding, past_rmrr };
        }
        let after = kind != RMRR_TYPE && kind >= AFTER_RMRR_FIRST && kind <= AFTER_RMRR_LAST;
        past_rmrr = past_rmrr || after;
        each.each(kind, &table[at..at + length]);
        at += length;
    }
    Walked { cut_short: false, past_rmrr }
}

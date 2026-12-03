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

/* The two reads kern_lookups (lookups.rs) makes of a face's GPOS: the
 * lookups its 'kern' features name, and each lookup's pair subtables, both
 * held to the bounds lookups.rs sets. */

use alloc::vec::Vec;

use super::lookups::{MAX_INDICES_READ, MAX_LOOKUPS};
use super::read::{u16_at, u32_at};

/* Lookup indices of the 'kern' features in the FeatureList, each once:
 * at most MAX_LOOKUPS of them, from at most MAX_INDICES_READ read. */
pub(super) fn kern_lookup_indices(d: &[u8], gpos: usize) -> Option<Vec<u16>> {
    let features = gpos + u16_at(d, gpos + 6)? as usize;
    let mut out = Vec::new();
    let mut read = 0;
    for f in 0..u16_at(d, features)? as usize {
        let rec = features + 2 + 6 * f;
        if d.get(rec..rec + 4) != Some(&b"kern"[..]) {
            continue;
        }
        let table = features + u16_at(d, rec + 4)? as usize;
        for k in 0..u16_at(d, table + 2)? as usize {
            if out.len() == MAX_LOOKUPS || read == MAX_INDICES_READ {
                return Some(out);
            }
            read += 1;
            let index = u16_at(d, table + 4 + 2 * k)?;
            if !out.contains(&index) {
                out.push(index);
            }
        }
    }
    Some(out)
}

/* The pair subtables of lookup `index` in the LookupList at `list`, at
 * most `room` of them. */
pub(super) fn pair_subtables(d: &[u8], list: usize, index: u16, room: usize) -> Option<Vec<usize>> {
    let lookup = list + u16_at(d, list + 2 + 2 * index as usize)? as usize;
    let kind = u16_at(d, lookup)?;
    let mut out = Vec::new();
    for s in 0..u16_at(d, lookup + 4)? as usize {
        if out.len() == room {
            break;
        }
        let sub = lookup + u16_at(d, lookup + 6 + 2 * s)? as usize;
        match kind {
            2 => out.push(sub),
            9 if u16_at(d, sub + 2)? == 2 => out.push(sub + u32_at(d, sub + 4)? as usize),
            _ => {}
        }
    }
    Some(out)
}

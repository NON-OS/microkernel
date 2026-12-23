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

//! What a write did to the sectors the witness holds (`witness.rs`), and
//! whether it would leave none to check by.

use alloc::vec::Vec;

use super::witness::{Sector, Witness};
use crate::sink::SECTOR_SIZE;

impl Witness {
    // True when `data` at `lba` would cover every sector held: the writes
    // after it would have nothing to check by.
    pub(super) fn would_blind(&self, lba: u64, data: &[u8]) -> bool {
        let mut held = self.held.clone();
        note_held(&mut held, &self.candidates, lba, data);
        !self.held.is_empty() && held.is_empty()
    }

    // What `data` at `lba` did to the sectors held.
    pub(super) fn note(&mut self, lba: u64, data: &[u8]) {
        note_held(&mut self.held, &self.candidates, lba, data);
    }
}

fn note_held(held: &mut Vec<(u64, Sector)>, candidates: &[(u64, Sector)], lba: u64, data: &[u8]) {
    let sectors = (data.len() / SECTOR_SIZE) as u64;
    let end = lba.saturating_add(sectors);
    let bytes_at = |at: u64| {
        let from = usize::try_from(at.checked_sub(lba)?).ok()?.checked_mul(SECTOR_SIZE)?;
        data.get(from..from.checked_add(SECTOR_SIZE)?)
    };
    held.retain(|(at, sector)| {
        !(lba..end).contains(at) || bytes_at(*at).is_some_and(|b| b == sector)
    });
    for (at, sector) in candidates {
        let landed = (lba..end).contains(at) && bytes_at(*at).is_some_and(|b| b == sector);
        if landed && !held.iter().any(|h| h.0 == *at) {
            held.push((*at, *sector));
        }
    }
}

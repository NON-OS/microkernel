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

//! Why described DARTs were left out: how many for each reason, then the raw
//! PARAMS3, PARAMS4 and PROTECT words with every DART that read them. All zero
//! is a DART not powered, a nonzero width one the driver refuses.

use crate::sys::serial::Line;

use super::super::refused::Refused;

#[derive(Default)]
pub(super) struct Tally {
    pub(super) unmapped: u64,
    locked: u64,
    geometry: u64,
    refused: Refused,
}

/// Windows named on one line, so that it fits the width of a panel.
const BASES_PER_LINE: usize = 7;

impl Tally {
    pub(super) fn refused(&mut self, base: u64, words: [u32; 3], locked: bool) {
        *(if locked { &mut self.locked } else { &mut self.geometry }) += 1;
        self.refused.add(base, words);
    }

    pub(super) fn say(&self, described: usize, kept: usize) {
        let counts = [described as u64, kept as u64, self.locked, self.geometry, self.unmapped];
        super::summary::keep(counts, self.refused.first());
        let mut l = Line::new();
        l.str(b"[DART] ").dec(described as u64).str(b" described, ").dec(kept as u64);
        l.str(b" usable; locked ").dec(self.locked).str(b", geometry refused ");
        l.dec(self.geometry).str(b", window not mapped ").dec(self.unmapped);
        l.end();
        for group in &self.refused.0 {
            let [p3, p4, protect] = group.words;
            let mut l = Line::new();
            l.str(b"[DART] refused ").dec(group.bases.len() as u64);
            l.str(b": PARAMS3 ").hex(u64::from(p3));
            l.str(b" (oas ").dec(u64::from(p3 >> 24 & 0x3f)).str(b" ias ");
            l.dec(u64::from(p3 >> 16 & 0x3f)).str(b") PARAMS4 ").hex(u64::from(p4));
            l.str(b" PROTECT ").hex(u64::from(protect)).end();
            for bases in group.bases.chunks(BASES_PER_LINE) {
                let mut l = Line::new();
                l.str(b"[DART]  at");
                bases.iter().for_each(|base| {
                    l.str(b" ").hex(*base);
                });
                l.end();
            }
        }
    }
}

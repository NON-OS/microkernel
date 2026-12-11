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

//! `Reasm::insert`: holds an out-of-order segment, up to REASM_MAX_SEGS, keeping
//! the longer of two at one sequence number.

use alloc::vec::Vec;

use crate::tcp::REASM_MAX_SEGS;

use super::Reasm;

impl Reasm {
    pub fn insert(&mut self, s: u32, data: Vec<u8>) {
        if data.is_empty() || self.segs.len() >= REASM_MAX_SEGS {
            return;
        }
        // A retransmission packed again can start where a held segment does
        // and carry more; the longer of the two is kept.
        let held = self.segs.entry(s).or_default();
        if data.len() > held.len() {
            *held = data;
        }
    }
}

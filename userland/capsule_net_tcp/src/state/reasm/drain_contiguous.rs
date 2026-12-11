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

//! `Reasm::drain_contiguous`: joins held segments from RCV.NXT onward in sequence
//! order across wrap, stopping at the first gap.

use alloc::vec::Vec;

use crate::tcp::seq;

use super::Reasm;

impl Reasm {
    pub fn drain_contiguous(&mut self, mut rcv_nxt: u32) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            /*
             * Keys are plain u32s and the map orders them as numbers, which is
             * not sequence order once the space wraps: just below 2^32 the
             * held segment that comes next has the largest key, and taking
             * the smallest stopped the drain at a gap that was not there and
             * left segments already passed holding their slots for good. The
             * next segment is the one earliest relative to RCV.NXT.
             */
            let Some(key) =
                self.segs.keys().copied().min_by_key(|k| k.wrapping_sub(rcv_nxt) as i32)
            else {
                break;
            };
            if !seq::leq(key, rcv_nxt) {
                break;
            }
            let Some(data) = self.segs.remove(&key) else {
                break;
            };
            let end = key.wrapping_add(data.len() as u32);
            if seq::gt(end, rcv_nxt) {
                // The seq-window guards above imply skip < data.len(), but clamp
                // defensively so a future change to the comparators or to the
                // acceptance in insert() can never turn this into an OOB slice
                // panic (a remote DoS) on attacker-chosen sequence numbers.
                let skip = (rcv_nxt.wrapping_sub(key) as usize).min(data.len());
                out.extend_from_slice(&data[skip..]);
                rcv_nxt = end;
            }
        }
        out
    }
}

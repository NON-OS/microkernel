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

//! One fragment taken: placed by its own header, refused or dropped as a
//! copy, and the message handed back whole once its last piece lands.

use alloc::vec::Vec;

use super::super::assembly::Assembly;
use super::types::{Collected, Reassembly, MESSAGE_MAX, PENDING_BYTES_MAX};
use crate::message::parse;

impl Reassembly {
    /// Take one fragment, and hand back the message once it completes one.
    ///
    /// The mixnet does not preserve order, so a fragment is placed by the
    /// position in its own header rather than by when it turned up. A repeat
    /// is dropped rather than counted twice, which would otherwise let a
    /// replayed fragment complete a message that is still missing a piece.
    pub fn collect(&mut self, fragment: &[u8], now_ms: i64) -> Collected {
        let Some((header, payload)) = parse(fragment) else {
            return Collected::Refused;
        };
        self.sweep(now_ms);
        if self.recently_done(header.set_id) {
            return Collected::Duplicate;
        }
        let at = header.current as usize - 1;

        match self.pending.iter().position(|a| a.holds(header.set_id)) {
            // One set has one size. A fragment naming a different one for a
            // set already under way is not part of it.
            Some(i) if self.pending[i].total != header.total => return Collected::Refused,
            Some(i) if self.pending[i].pieces.get(at).is_some_and(|p| p.is_some()) => {
                return Collected::Duplicate;
            }
            Some(_) => {}
            None => {
                let Some(projected) = (header.total as usize).checked_mul(payload.len()) else {
                    return Collected::Refused;
                };
                if projected > MESSAGE_MAX {
                    return Collected::Refused;
                }
                self.make_room(None, projected);
                self.pending.push(Assembly::new(header.set_id, header.total, now_ms));
            }
        }

        // The pool is bounded by what it holds, checked as each piece lands:
        // the size of a set is only known for certain once all of it is in.
        if self.bytes.saturating_add(payload.len()) > PENDING_BYTES_MAX {
            self.make_room(Some(header.set_id), payload.len());
        }
        if self.bytes.saturating_add(payload.len()) > PENDING_BYTES_MAX {
            return Collected::Refused;
        }
        let Some(idx) = self.pending.iter().position(|a| a.holds(header.set_id)) else {
            return Collected::Refused;
        };
        let assembly = &mut self.pending[idx];
        let Some(grown) = assembly.bytes.checked_add(payload.len()) else {
            return Collected::Refused;
        };
        if grown > MESSAGE_MAX {
            return Collected::Refused;
        }
        let Some(place) = assembly.pieces.get_mut(at) else {
            return Collected::Refused;
        };
        *place = Some(payload.to_vec());
        assembly.held += 1;
        assembly.bytes = grown;
        assembly.touched_ms = now_ms;
        self.bytes = self.bytes.saturating_add(payload.len());

        if assembly.held < assembly.total {
            return Collected::Held;
        }
        let done = self.pending.remove(idx);
        self.bytes = self.bytes.saturating_sub(done.bytes);
        self.remember_done(done.set_id);
        let mut out = Vec::with_capacity(done.bytes);
        for piece in done.pieces.iter() {
            match piece {
                Some(piece) => out.extend_from_slice(piece),
                None => return Collected::Refused,
            }
        }
        Collected::Complete(out)
    }
}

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

//! A request that failed on the card. Card detect is read at once: a card
//! taken out under the request, or swapped, answers it as no medium, so the
//! client can tell a card gone from a failed sector, and the line saying so
//! goes with the one that names the removal. A card still in the slot that
//! did not answer in time is said in plain words each time a request is
//! given up; each costs the whole bound, so the lines come no faster than
//! the requests do.

use super::super::env::{Clock, Log, Mmio};
use super::super::error::EmmcError;
use super::super::text::Line;
use super::Slot;

impl<M: Mmio + Clone, C: Clock + Clone, L: Log + Clone> Slot<M, C, L> {
    /// What a `what` ("read", "write") that failed with `e` is answered.
    pub fn failed(&mut self, e: EmmcError, what: &[u8]) -> EmmcError {
        self.refresh();
        let mut l = Line::new();
        if self.disk.is_none() || self.changed {
            l.s(b"the card was taken out; the ").s(what).s(b" did not land");
            self.parts.log.line(l.as_bytes());
            return EmmcError::NoMedium;
        }
        if matches!(e, EmmcError::CmdTimeout(_) | EmmcError::NoCompletion(_) | EmmcError::CardStuck)
        {
            l.s(b"the card did not answer in time; the ").s(what).s(b" was given up");
            self.parts.log.line(l.as_bytes());
        }
        e
    }
}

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

//! A command that never went out: one queued behind a packet the FIFO does not
//! take whole. Nothing may go in the middle of that packet, so it fails in its
//! turn, and who asked for it does not wait for ever. Pure.

use super::dchid_start::Start;
use super::dchid_start_types::Cmd;

impl Start {
    /// Take the first command queued off the queue.
    pub(super) fn unqueue(&mut self) -> Option<Cmd> {
        let c = self.queue[0].take()?;
        self.queue.copy_within(1..self.queued, 0);
        self.queued -= 1;
        self.queue[self.queued] = None;
        Some(c)
    }

    /// The first command queued fails unsent. MTP never saw its sequence, so
    /// the next one to that interface has it.
    pub(super) fn not_sent(&mut self) {
        let seq = self.seq;
        self.outstanding = self.unqueue();
        self.timed_out();
        self.seq = seq;
    }
}

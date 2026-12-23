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
//! The power button this capsule leaves to the kernel's poll. Its enable
//! stays on, since some hardware latches a press only then (QEMU's PM1, not
//! the ACPI 6.5, 4.8.1.1 way). A press then raises the SCI here too: the
//! enable is turned off so the line falls, the status is left for the poll
//! to read and clear, and the enable goes back on once it has. With no poll
//! the status stays, and one press raises one SCI and no more.

use super::error::EventsError;
use super::io::EventIo;
use super::pm1::PWRBTN;
use super::state::Events;

/// Whose button it is, and whether its enable is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Left {
    /// Served here, or no fixed button.
    No,
    /// The poll's, enabled.
    Armed,
    /// The poll's, a press waiting for it.
    Waiting,
}

impl Events {
    /// The PM1 enables as they stand: what is served here, and the button
    /// left to the poll.
    pub fn enables(&self) -> u16 {
        self.fixed | if self.left == Left::Armed { PWRBTN } else { 0 }
    }

    fn turn(&mut self, io: &mut impl EventIo, left: Left) -> Result<(), EventsError> {
        self.left = left;
        self.pm1.set_enable(io, self.enables()).then_some(()).ok_or(EventsError::Io)
    }

    /// From an SCI that found `status`: a press of the poll's stops raising it.
    pub(super) fn leave_press(
        &mut self,
        io: &mut impl EventIo,
        status: u16,
    ) -> Result<(), EventsError> {
        if self.left == Left::Armed && status & PWRBTN != 0 {
            return self.turn(io, Left::Waiting);
        }
        Ok(())
    }

    /// From the capsule's loop: the button enabled again once the poll has
    /// taken the press.
    pub fn press_taken(&mut self, io: &mut impl EventIo) -> Result<(), EventsError> {
        if self.left != Left::Waiting {
            return Ok(());
        }
        match self.pm1.status(io).ok_or(EventsError::Io)? & PWRBTN {
            0 => self.turn(io, Left::Armed),
            _ => Ok(()),
        }
    }
}

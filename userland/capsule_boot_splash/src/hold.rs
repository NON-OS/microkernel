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

//! The splash's own keyboard grab, asked again a few times a second. Setup,
//! the installer and the desktop take the keyboard from the splash once
//! their scene is placed, so a grab the splash held and is now refused
//! (E_BUSY) means the screen is theirs and the splash steps aside. A grab
//! it never held says nothing: the router may not have answered yet, or a
//! holder that never yields may be up. Any other refusal says nothing too.

pub(crate) const REASK_MS: i64 = 250;
pub(crate) const E_BUSY: i32 = -16;

pub(crate) struct Hold {
    held: bool,
    displaced: bool,
    next_at: i64,
}

impl Hold {
    /// After the first ask, answered `first` at `now`.
    pub(crate) fn new(first: Result<(), i32>, now: i64) -> Self {
        let mut h = Hold { held: false, displaced: false, next_at: now };
        h.answer(first, now);
        h
    }

    /// Whether it is time to ask again.
    pub(crate) fn due(&self, now: i64) -> bool {
        !self.displaced && now >= self.next_at
    }

    /// The router's answer to an ask made at `now`.
    pub(crate) fn answer(&mut self, r: Result<(), i32>, now: i64) {
        match r {
            Ok(()) => self.held = true,
            Err(E_BUSY) if self.held => self.displaced = true,
            Err(_) => {}
        }
        self.next_at = now.saturating_add(REASK_MS);
    }

    /// The keyboard was handed on to whoever took the screen.
    pub(crate) fn displaced(&self) -> bool {
        self.displaced
    }
}

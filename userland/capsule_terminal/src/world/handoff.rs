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

//! What passes between the world and the shell behind it: the almanac
//! asks which commands have been run, to mark them, and hands back the
//! one picked, to be typed at the prompt as the console is entered.

use alloc::vec::Vec;

use nonos_app_skeleton::EventOutcome;

use super::book::Turn;
use super::World;

impl World {
    /// A key going down while the almanac or the market is open.
    pub(super) fn read_book(&mut self, code: u32) -> EventOutcome {
        let turn = if self.shop.open { self.shop.key(code) } else { self.book.key(code) };
        match turn {
            Turn::Took => {
                self.guide.pass(super::guide::Step::Console);
                self.open_door(true, nonos_libc::mk_uptime_ms());
                EventOutcome::Repaint
            }
            Turn::Moved | Turn::Closed => EventOutcome::Repaint,
            Turn::Nothing => EventOutcome::Idle,
        }
    }

    /// True once after the almanac opens: it wants `know`.
    pub fn wants_known(&mut self) -> bool {
        core::mem::take(&mut self.book.wants_known)
    }

    /// The names of the commands run in this tab.
    pub fn know(&mut self, names: Vec<Vec<u8>>) {
        self.book.know(names);
    }

    /// The command picked in the almanac, to type at the prompt.
    pub fn take_typed(&mut self) -> Option<Vec<u8>> {
        self.book.typed.take().or_else(|| self.shop.typed.take())
    }
}

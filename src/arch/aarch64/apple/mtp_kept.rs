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

//! What is kept of MTP for who asks why the keyboard is not up: the step it
//! reached, why it ended, and what its DART stopped. Pure.

use super::mtp_off::Off;
use super::mtp_state::Reached;
use super::mtp_state_words::words;

pub struct Kept {
    reached: Reached,
    off: Option<Off>,
    /// What the first fault of its DART says.
    stopped: Option<Off>,
    /// A fault was told, before the keyboard was up or since.
    told: bool,
    /// The keyboard was up once.
    up: bool,
    /// It came up, and its DART was not looked at since.
    turned: bool,
}

impl Kept {
    pub const EMPTY: Self = Kept {
        reached: Reached::Nothing,
        off: None,
        stopped: None,
        told: false,
        up: false,
        turned: false,
    };

    /// A keyboard that is up was held back by no fault of before: one told
    /// on would hide why MTP ends later.
    pub fn reached(&mut self, reached: Reached) {
        self.reached = reached;
        if reached == Reached::Enabled {
            self.stopped = None;
            self.turned |= !self.up;
            self.up = true;
        }
    }

    pub fn off(&mut self, why: Off) {
        self.off = Some(why);
    }

    /// Its DART was looked at, and `fault` is what it held; whether the log
    /// still lacks it. One is told before the keyboard is up and one after, so
    /// a DART that faults on and on does not fill the log. What the first look
    /// after it came up finds is older, and never the one of after.
    ///
    /// Kept only while the keyboard is not up: one that types is held back
    /// by no fault, and the crash that may follow has a code of its own.
    pub fn looked(&mut self, fault: Option<Off>) -> bool {
        if let Some(why) = fault.filter(|_| self.waits_for().is_some()) {
            self.stopped.get_or_insert(why);
        }
        let told = self.told;
        self.told = !core::mem::take(&mut self.turned) && (told || fault.is_some());
        fault.is_some() && !told
    }

    /// Whether to look at its DART: the log lacks a fault, or the keyboard
    /// came up and one of before is to be read out of the way.
    pub fn wants_fault(&self) -> bool {
        !self.told || self.turned
    }

    /// Why the keyboard is not enabled, None once it is. What the DART
    /// stopped is told in place of all that may follow from it.
    pub fn waits_for(&self) -> Option<&'static str> {
        words(self.reached, self.stopped.or(self.off))
    }
}

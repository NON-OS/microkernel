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

//! Whether keys are being typed. The trackpad lies under the hands at the
//! keys, so a tap then is the heel of a hand and no click. Which keys they
//! are is not kept, only when the last one went down.

use nonos_hid_decode::{boot_report::BootReport, key_changes::key_changes};

/// A tap this soon after a key is none. Chosen here, not measured.
const FRESH_MS: u64 = 300;
/// Ctrl, Alt and the command key of both sides, but for the right Alt, which
/// types characters: with one held, a key is a shortcut and a click may
/// follow at once.
const SHORTCUT: u8 = 0b1001_1101;

#[derive(Default)]
pub struct Typing {
    now: u64,
    last: Option<u64>,
}

impl Typing {
    pub fn tick(&mut self, now_ms: u64) {
        self.now = now_ms;
    }

    pub fn typed(&mut self) {
        self.last = Some(self.now);
    }

    pub fn fresh(&self) -> bool {
        self.last.is_some_and(|last| self.now.saturating_sub(last) < FRESH_MS)
    }
}

/// Whether a key that types goes down in `report`; `held` becomes its keys.
pub fn types(held: &mut [u8; 6], report: &BootReport) -> bool {
    let mut down = false;
    *held = key_changes(held, report, |_, pressed| down |= pressed);
    down && report.modifiers & SHORTCUT == 0
}

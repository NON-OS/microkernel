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

//! The keyring's side of the lock screen (screen.rs): its answer to a
//! check, which wipes the field and opens the screen, counts a wrong entry
//! or holds the next attempt; the wait it holds the next one for, as it
//! stood at start; and what is left of that wait.

use super::{Checked, LockScreen, Note, Phase};

impl LockScreen {
    /// Milliseconds before the keyring takes another attempt.
    pub fn wait_left(&self, now_ms: i64) -> u64 {
        u64::try_from(self.open_at_ms.saturating_sub(now_ms)).unwrap_or(0)
    }

    /// The keyring's answer. The field is wiped whatever it said.
    pub fn answered(&mut self, checked: Checked, now_ms: i64) {
        self.field.clear();
        match checked {
            Checked::Right => {
                self.phase = Phase::Open;
                self.note = Note::None;
                self.open_at_ms = 0;
            }
            Checked::Wrong { failures, wait_ms } => {
                self.phase = Phase::Locked;
                self.note = Note::Wrong { failures };
                self.open_at_ms = now_ms.saturating_add(i64::from(wait_ms));
            }
            Checked::Wait { wait_ms } => {
                self.phase = Phase::Locked;
                self.open_at_ms = now_ms.saturating_add(i64::from(wait_ms));
            }
            Checked::Unavailable => {
                self.phase = Phase::Locked;
                self.note = Note::Unavailable;
            }
        }
    }

    /// The wait the keyring holds the next attempt for, as read from its
    /// standing at start (a count kept across a restart).
    pub fn hold_for(&mut self, wait_ms: u32, now_ms: i64) {
        self.open_at_ms = now_ms.saturating_add(i64::from(wait_ms));
    }
}

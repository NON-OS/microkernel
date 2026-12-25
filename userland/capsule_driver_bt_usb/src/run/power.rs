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

//! Whether the radio may be up: the Bluetooth setting (`BluetoothRadio`),
//! kept across a restart, as the policy store answers it. Off, no controller
//! is looked for or brought up, a live link is ended, and the one that runs
//! is reset and given back; nothing is sent to it until it is turned on. A
//! setting not answered yet keeps the radio down, so a boot that kept it off
//! never brings it up first. The store is asked at most once a `LOOK_MS`.

/// The longest the radio runs on after it was turned off.
pub const LOOK_MS: u64 = 1_000;

/// How long a controller with nothing to look for waits between two looks
/// at the setting: the request that starts a scan ends the wait at once
/// (`Desk::wait_for`), so only the turning off waits on it, and that is
/// read once a `LOOK_MS` at most anyway.
pub const IDLE_MS: u64 = LOOK_MS;

pub struct Power {
    /// The setting as last read; `None` until the store answered.
    on: Option<bool>,
    /// When the store is next asked.
    next_ms: u64,
}

impl Power {
    pub const fn new() -> Self {
        Self { on: None, next_ms: 0 }
    }

    /// Whether the radio may be up at `now_ms`. `read` asks the store; it is
    /// called once a `LOOK_MS` at most, and an answer it does not give keeps
    /// the last one, or the radio down before any.
    pub fn on(&mut self, now_ms: u64, read: impl FnOnce() -> Option<bool>) -> bool {
        if now_ms >= self.next_ms {
            self.next_ms = now_ms.saturating_add(LOOK_MS);
            if let Some(on) = read() {
                self.on = Some(on);
            }
        }
        self.on == Some(true)
    }

    /// Whether the store has answered: off then is the person's choice, not
    /// a store that has not started yet.
    pub fn known(&self) -> bool {
        self.on.is_some()
    }
}

impl Default for Power {
    fn default() -> Self {
        Self::new()
    }
}

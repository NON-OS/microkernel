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

/* How long screen 1 waits for a key before it offers the pointer's way. */

pub const QUIET_MS: u64 = 8_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quiet {
    /* When setup first showed screen 1. */
    pub since_ms: u64,
    /* A key has come from a keyboard since. */
    pub key_seen: bool,
}

impl Quiet {
    pub fn keyless(&self, now_ms: u64) -> bool {
        !self.key_seen && now_ms.saturating_sub(self.since_ms) >= QUIET_MS
    }
}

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
    /* When the quiet began: setup showing screen 1, or the last key. */
    pub since_ms: u64,
    /* A key has come from a keyboard since. */
    pub key_seen: bool,
    /* A key came and the quiet is to start again at the next look. */
    pub fresh: bool,
    /* The pointer was pressed since the last key. */
    pub pointed: bool,
}

impl Quiet {
    /*
     * Before any key, the quiet alone offers the keyboard on screen. After
     * one, a keyboard that went quiet and a person who took to the pointer
     * offer it again: the keyboard may have gone, and a passphrase is still
     * to be typed.
     */
    pub fn keyless(&mut self, now_ms: u64) -> bool {
        if self.fresh {
            self.since_ms = now_ms;
            self.fresh = false;
        }
        let quiet = now_ms.saturating_sub(self.since_ms) >= QUIET_MS;
        quiet && (!self.key_seen || self.pointed)
    }
}

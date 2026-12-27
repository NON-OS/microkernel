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

/*
 * Setup on a machine where no key comes. The pointer reaches every screen
 * (the rows, and the keys of the bottom strip, take clicks), but a name and
 * a passphrase are typed. When no key has come for QUIET_MS, screen 1 says
 * so in plain words with the keyboard drivers that run, and the screens
 * that take typing show a keyboard on screen whose keys send what typed
 * keys send. Nothing typed is shown on it. After a key, a keyboard that
 * then goes quiet for QUIET_MS while the pointer is used has the keyboard
 * on screen offered again, so one that went away strands no one.
 */

pub mod found;
pub mod grid;
pub mod quiet;

pub use found::{look, Found};
pub use grid::{caps, SHIFT};
pub use quiet::Quiet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keyless {
    pub quiet: Quiet,
    /* The keyboard drivers that ran when last looked. */
    pub found: Found,
    /* The Shift of the keyboard on screen. */
    pub shift: bool,
    /* No key has come for QUIET_MS: the notice and the keyboard are shown. */
    pub offered: bool,
}

impl Keyless {
    /*
     * At `now_ms`: offer the keyboard on screen once the quiet has lasted,
     * looking again at the drivers each time. Whether anything shown changed.
     */
    pub fn tick(&mut self, now_ms: u64, look: impl FnOnce() -> Found) -> bool {
        if !self.quiet.keyless(now_ms) {
            return false;
        }
        let found = look();
        let changed = !self.offered || found != self.found;
        self.offered = true;
        self.found = found;
        changed
    }

    /* A key came from a keyboard: it works, and nothing more is offered
     * while it keeps working. */
    pub fn key(&mut self) {
        self.quiet.key_seen = true;
        self.quiet.fresh = true;
        self.quiet.pointed = false;
        self.offered = false;
    }

    /* The pointer was pressed: counted toward offering the keyboard on
     * screen again once keys have stopped coming. */
    pub fn pointer(&mut self) {
        self.quiet.pointed = true;
    }
}

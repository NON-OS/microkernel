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
#![cfg(not(feature = "desktop-dock"))]

//! The Terminal opened once at login when the shell has no dock
//! (server/terminal_reach.rs). It is owed from the shell's start, which
//! follows the setup wizard, until it is first opened. It opens only once the
//! person is in: no lock screen, no passphrase prompt, the window manager's
//! notices subscribed, and the live-session offer answered or never shown.
//! The offer waits up to two minutes for a policy store that does not answer.
//! Whoever has a window open by then is at work, and nothing is brought in
//! front of it.

use super::live_prompt::LivePrompt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoginTerminal {
    opened: bool,
}

impl LoginTerminal {
    pub const fn new() -> Self {
        LoginTerminal { opened: false }
    }

    /// Whether to open it now. True at most once: the first time the desktop
    /// is `clear` and the offer is done, unless a window was open before.
    pub fn due(&mut self, clear: bool, live: LivePrompt, at_work: bool) -> bool {
        self.opened |= at_work;
        if self.opened || !clear || live != LivePrompt::Done {
            return false;
        }
        self.opened = true;
        true
    }
}

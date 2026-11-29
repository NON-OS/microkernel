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
//! Which answers the consent prompt for an installed app takes.
//!
//! The person's own Launchpad tap raises the prompt in answer to their own
//! input, so any key or click answers it. A Terminal's OP_LAUNCH raises it
//! too, and whatever runs in that Terminal can make the request: a script
//! could raise the prompt the instant before a key or click the person is
//! already making, and have that input answer a prompt they never saw. So a
//! prompt a request raised takes no input at all for `GUARD_MS` after it
//! appears, and after that it is approved only by a pointer click on its
//! button: a key may still decline it, never approve it.

/// How long a prompt a Terminal's request raised ignores every input. Well
/// past the time between two keystrokes or a double click.
pub const GUARD_MS: i64 = 600;

/// How the answer came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Via {
    Key,
    Click,
}

/// Whether an answer counts. `raised` is the uptime in milliseconds the
/// Terminal's request raised the prompt at, None when the person's own tap
/// did; `approve` is whether the answer is to approve.
pub fn counts(raised: Option<i64>, now: i64, via: Via, approve: bool) -> bool {
    let Some(at) = raised else {
        return true;
    };
    // A clock that reads before the prompt was raised is inside the guard.
    if now < at || now - at < GUARD_MS {
        return false;
    }
    !(approve && via == Via::Key)
}

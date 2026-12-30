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

//! When a window says its frames go unshown. While no frame of a window
//! that is not on the dock is shown, its frame loop reads none of its input
//! (hide_steps.rs waits_for_frame), so keys wait in its inbox unread. Past
//! `UNSHOWN_MS` of that the window says so on one line with why its last
//! frame was not shown, once until a frame is shown again. Pure but for
//! the last reason it keeps, so the proofs read it.

use core::sync::atomic::{AtomicU8, Ordering};

/// How long frames may go unshown before the window says so: the time the
/// kernel waits before it names a program that reads no message.
pub const UNSHOWN_MS: i64 = 5_000;

/// Why a frame was not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The compositor released no buffer within the wait for one.
    NoBuffer = 1,
    /// The present had no answer in time; its buffer is held.
    NoAnswer = 2,
    /// The compositor answered the present with a refusal.
    Refused = 3,
}

impl Why {
    pub fn words(self) -> &'static [u8] {
        match self {
            Why::NoBuffer => b"no buffer came back from the compositor",
            Why::NoAnswer => b"the compositor did not answer its present",
            Why::Refused => b"the compositor refused its present",
        }
    }
}

static LAST: AtomicU8 = AtomicU8::new(0);

/// A frame was not shown, for `why`.
pub fn note(why: Why) {
    LAST.store(why as u8, Ordering::Relaxed);
}

/// Why the last frame not shown was not, None before any.
pub fn last() -> Option<Why> {
    match LAST.load(Ordering::Relaxed) {
        1 => Some(Why::NoBuffer),
        2 => Some(Why::NoAnswer),
        3 => Some(Why::Refused),
        _ => None,
    }
}

#[derive(Clone, Copy, Default)]
pub struct Unshown {
    /// Uptime when frames first went unshown, None while one is shown.
    since: Option<i64>,
    /// Said since then.
    said: bool,
}

impl Unshown {
    /// Whether to say it at `now`, the input of the window `read` or not.
    pub fn due(&mut self, read: bool, now: i64) -> bool {
        if read {
            *self = Unshown::default();
            return false;
        }
        let since = *self.since.get_or_insert(now);
        if self.said || now.saturating_sub(since) < UNSHOWN_MS {
            return false;
        }
        self.said = true;
        true
    }
}

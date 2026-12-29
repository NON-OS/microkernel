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

//! A window whose program stopped answering, and what the keyboard does
//! about it. A program has stopped answering when input waits for its
//! focused window and it has taken none and committed no frame for
//! `HANG_MS`. Then, once per window: the keyboard goes back to the window
//! that had it before, and the window is marked as not answering. A key
//! meant for a marked window is dropped, never handed to the next one, so
//! what a person typed into a hung window never lands somewhere else. The
//! mark goes when the program answers again. Pure, so wm_proofs holds it;
//! the server feeds it the times and acts on what it says.

/// How long a program with input waiting may give no sign before its
/// window is marked.
pub const HANG_MS: u64 = 5_000;

/// How many windows can be marked at once.
pub const MARKED_MAX: usize = 8;

/// A window by its owner and id.
pub type Win = (u32, u32);

/// What the focused window's program has shown: when it last took input or
/// committed a frame, and since when input has waited for it, if it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub win: Win,
    pub answered_ms: u64,
    pub waiting_since_ms: Option<u64>,
}

/// Whether the program behind `seen` has stopped answering at `now_ms`:
/// input waits, and nothing came from it since that input or its last
/// answer, whichever is later, for `HANG_MS`.
pub const fn stopped(seen: &Seen, now_ms: u64) -> bool {
    match seen.waiting_since_ms {
        Some(since) => {
            let from = if since > seen.answered_ms { since } else { seen.answered_ms };
            now_ms.saturating_sub(from) >= HANG_MS
        }
        None => false,
    }
}

/// What a look at the focused window decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Marked {
    /// The window marked as not answering.
    pub hung: Win,
    /// Where the keyboard goes: the window that had it before, if any.
    pub focus_to: Option<Win>,
}

/// Where a key goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Deliver,
    /// Its window is marked: the key is dropped.
    Drop,
}

/// The windows marked as not answering.
pub struct Hangs {
    marked: [Option<Win>; MARKED_MAX],
}

impl Default for Hangs {
    fn default() -> Self {
        Self::new()
    }
}

impl Hangs {
    pub const fn new() -> Self {
        Self { marked: [None; MARKED_MAX] }
    }

    pub fn is_marked(&self, win: Win) -> bool {
        self.marked.contains(&Some(win))
    }

    /// Look at the focused window, `previous` the one that had the keyboard
    /// before it. Says once: a window already marked is not marked again.
    pub fn look(&mut self, seen: &Seen, previous: Option<Win>, now_ms: u64) -> Option<Marked> {
        if !stopped(seen, now_ms) || self.is_marked(seen.win) {
            return None;
        }
        match self.marked.iter_mut().find(|m| m.is_none()) {
            Some(slot) => *slot = Some(seen.win),
            None => {
                self.marked.rotate_left(1);
                self.marked[MARKED_MAX - 1] = Some(seen.win);
            }
        }
        let focus_to = previous.filter(|&p| p != seen.win && !self.is_marked(p));
        Some(Marked { hung: seen.win, focus_to })
    }

    /// A key for `win`.
    pub fn route(&self, win: Win) -> Route {
        if self.is_marked(win) {
            Route::Drop
        } else {
            Route::Deliver
        }
    }

    /// The program of `win` answered: it took input or committed a frame.
    /// True when that ended a mark.
    pub fn answered(&mut self, win: Win) -> bool {
        match self.marked.iter_mut().find(|m| **m == Some(win)) {
            Some(slot) => {
                *slot = None;
                true
            }
            None => false,
        }
    }
}

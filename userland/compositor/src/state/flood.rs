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

//! A program that sends damage faster than any screen shows it. Every
//! commit is served in the order it came; each program's are counted over
//! WINDOW_MS. Past PER_WINDOW in that time, its first commit in each pass
//! damages its windows whole, and the rest of its commits in that pass are
//! answered at once and drawn no more: the whole windows composed at the
//! end of the pass show everything they would have, so no pixel is lost,
//! and each costs the serve loop a receive and an answer, not a damage
//! merge. The drain does not count them in the pass's batch
//! (server/runner/drain.rs), so a flood ahead of another program's request
//! in the inbox is passed in a few frames, not a batch a frame. Its frame
//! says so (scene/watch.rs FLOOD) for SHOWN_MS after the last commit past
//! its share. Pure: compositor_proofs holds it.

/// The time commits are counted over.
pub const WINDOW_MS: i64 = 100;
/// Commits one program may have drawn as asked in WINDOW_MS: an app at 120
/// frames a second sending four a frame stays under it. A program past it
/// is not waiting for frames.
pub const PER_WINDOW: u16 = 64;
/// How long its frame says so after its last commit past its share.
pub const SHOWN_MS: i64 = 2000;
/// Programs told apart at once; one past them is never cut short.
const ROOM: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Commit {
    /// Drawn as asked.
    Take,
    /// Past its share, the first this pass: its windows are damaged whole.
    Whole,
    /// Already damaged whole this pass: answered, not drawn again.
    Drop,
}

#[derive(Clone, Copy, Default)]
struct Seen {
    pid: u32,
    count: u16,
    from: i64,
    whole: bool,
    until: i64,
}

#[derive(Default)]
pub struct Flood {
    seen: [Seen; ROOM],
}

impl Flood {
    /// A commit from `pid` at `now` (uptime ms).
    pub fn commit(&mut self, pid: u32, now: i64) -> Commit {
        let Some(s) = self.slot(pid, now) else {
            return Commit::Take;
        };
        if now.saturating_sub(s.from) >= WINDOW_MS || now < s.from {
            (s.count, s.from) = (0, now);
        }
        s.count = s.count.saturating_add(1);
        if s.count <= PER_WINDOW {
            return Commit::Take;
        }
        s.until = now.saturating_add(SHOWN_MS);
        if core::mem::replace(&mut s.whole, true) {
            Commit::Drop
        } else {
            Commit::Whole
        }
    }

    /// Whether `pid`'s next commit this pass is answered without drawing.
    pub fn dropping(&self, pid: u32) -> bool {
        pid != 0 && self.seen.iter().any(|s| s.pid == pid && s.whole)
    }

    /// Whether `pid` went past its share less than SHOWN_MS before `now`.
    pub fn flooding(&self, pid: u32, now: i64) -> bool {
        pid != 0 && self.seen.iter().any(|s| s.pid == pid && s.until > now)
    }

    /// A pass composed its frame: what was drawn whole is on the screen,
    /// and a program still past its share is drawn whole again by its next
    /// commit.
    pub fn frame_done(&mut self) {
        self.seen.iter_mut().for_each(|s| s.whole = false);
    }

    /// `pid`'s place: the one it has, else one free or quiet.
    fn slot(&mut self, pid: u32, now: i64) -> Option<&mut Seen> {
        if pid == 0 {
            return None;
        }
        let quiet = |s: &Seen| {
            s.pid == 0 || (now.saturating_sub(s.from) >= WINDOW_MS && s.until <= now && !s.whole)
        };
        let at = self
            .seen
            .iter()
            .position(|s| s.pid == pid)
            .or_else(|| self.seen.iter().position(quiet))?;
        let s = &mut self.seen[at];
        if s.pid != pid {
            *s = Seen { pid, from: now, ..Seen::default() };
        }
        Some(s)
    }
}

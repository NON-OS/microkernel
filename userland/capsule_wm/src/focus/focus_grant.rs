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

//! A one-shot permission, from the desktop shell, for one process to take
//! keyboard focus without a press (focus/grant.rs). The shell sends one when a
//! person opens an app from the dock, the launcher, a menu, a key or the
//! terminal: the app woken or started for it opens focused, and nothing else.

/// How long a grant waits to be used before it is gone; for an app about to
/// start, how soon after the grant its instance must start.
pub const GRANT_MS: u64 = 2_000;
/// How long an instance started for a grant may take to open its first
/// window: the time the shell follows a launch for (its launch DEADLINE_MS).
/// A Terminal on one core under emulation takes longer than GRANT_MS to reach
/// its window, and would open with the keys still going to the last window.
pub const STARTING_OPEN_MS: u64 = 30_000;
pub use super::asker::Asker;
/// The longest name a grant holds, for the proofs (wm_proofs
/// focus_grant_edge_tests.rs), which reach it through the grant.
#[cfg(test)]
pub use super::asker::NAME_MAX;
use super::target::is_instance;
pub use super::target::Target;

/// At most one grant outstanding: a new one replaces the last. Beside it, at
/// most one pass: the word of the focus holder that the open it is about to ask
/// the shell for is the person (OP_FOCUS_PASS).
#[derive(Default)]
pub struct Grants {
    held: Option<(Target, u64)>,
    /// The passer thread group and when it passed.
    pass: Option<(u32, u64)>,
}

impl Grants {
    pub const fn new() -> Self {
        Self { held: None, pass: None }
    }

    /// The focus holder, thread group `group`, passes the input of the person on,
    /// at `now_ms`; a pass before it is replaced.
    pub fn pass(&mut self, group: u32, now_ms: u64) {
        self.pass = Some((group, now_ms));
    }

    /// The grant of the shell for an open `requester` (a thread group) asked of
    /// it: held only when that requester passed within GRANT_MS and still
    /// holds focus (`holder`). The pass is gone after this either way.
    pub fn offer_passed(
        &mut self,
        target: Target,
        now_ms: u64,
        requester: Option<u32>,
        holder: Option<u32>,
    ) -> bool {
        let passed = self.pass.take().is_some_and(|(by, at)| {
            Some(by) == requester && Some(by) == holder && now_ms >= at && now_ms - at <= GRANT_MS
        });
        if passed {
            self.offer(target, now_ms);
        }
        passed
    }

    /// The focus holder, thread group `by`, hands the keys to the running
    /// process `target` (OP_FOCUS_HAND): held, as a grant is, only when `by`
    /// holds focus (`holder`) and `target` is another process.
    pub fn hand(
        &mut self,
        target: Target,
        now_ms: u64,
        by: Option<u32>,
        holder: Option<u32>,
    ) -> bool {
        let Target::Running { group, .. } = target else { return false };
        let ok = by.is_some() && by == holder && Some(group) != by;
        if ok {
            self.offer(target, now_ms);
        }
        ok
    }

    /// Hold `target`, issued at `now_ms`, in place of any grant before it.
    pub fn offer(&mut self, target: Target, now_ms: u64) {
        self.held = Some((target, now_ms));
    }

    /// Use the grant if it names `asker` and has not expired. A used or
    /// expired grant is gone.
    pub fn take(&mut self, asker: &Asker, now_ms: u64) -> bool {
        let Some((target, issued)) = self.held else { return false };
        let good_for = match target {
            Target::Running { .. } => GRANT_MS,
            Target::Starting { .. } => STARTING_OPEN_MS,
        };
        if now_ms < issued || now_ms - issued > good_for {
            self.held = None;
            return false;
        }
        let fits = match target {
            Target::Running { group, started_ms } => {
                asker.group == Some(group) && asker.started_ms == Some(started_ms)
            }
            Target::Starting { name, len } => {
                asker.group.is_some()
                    && is_instance(asker.name(), &name[..usize::from(len)])
                    && asker.started_ms.is_some_and(|s| s >= issued && s - issued <= GRANT_MS)
            }
        };
        if fits {
            self.held = None;
        }
        fits
    }
}

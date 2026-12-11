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

/// How long a grant waits to be used before it is gone.
pub const GRANT_MS: u64 = 2_000;
pub use super::asker::{Asker, NAME_MAX};

/// What a grant names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// A running process: its thread group and the moment it started, so a
    /// later process given the same pid does not match.
    Running { group: u32, started_ms: u64 },
    /// An instance not started yet: the name of the app, which the kernel gives the
    /// instance (or the name and a number, `app.terminal.2`), and which must
    /// start after the grant.
    Starting { name: [u8; NAME_MAX], len: u8 },
}

impl Target {
    /// The instance named `name`; None for an empty name or one too long.
    pub fn starting(name: &[u8]) -> Option<Target> {
        if name.is_empty() || name.len() > NAME_MAX {
            return None;
        }
        let mut buf = [0u8; NAME_MAX];
        buf[..name.len()].copy_from_slice(name);
        Some(Target::Starting { name: buf, len: name.len() as u8 })
    }
}

/// `name` is `base` or a numbered instance of it.
fn is_instance(name: &[u8], base: &[u8]) -> bool {
    match name.strip_prefix(base) {
        Some([]) => true,
        Some([b'.', digits @ ..]) => !digits.is_empty() && digits.iter().all(u8::is_ascii_digit),
        _ => false,
    }
}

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

    /// Hold `target`, issued at `now_ms`, in place of any grant before it.
    pub fn offer(&mut self, target: Target, now_ms: u64) {
        self.held = Some((target, now_ms));
    }

    /// Use the grant if it names `asker` and has not expired. A used or
    /// expired grant is gone.
    pub fn take(&mut self, asker: &Asker, now_ms: u64) -> bool {
        let Some((target, issued)) = self.held else { return false };
        if now_ms < issued || now_ms - issued > GRANT_MS {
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
                    && asker.started_ms.is_some_and(|s| s >= issued)
            }
        };
        if fits {
            self.held = None;
        }
        fits
    }
}

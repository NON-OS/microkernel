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

//! Who may take keyboard focus without a press. A press on a window always
//! focuses it (press.rs); this rule is for a window that asks (OP_WINDOW_FOCUS)
//! or opens. Without it any capsule with a window could take the next keys
//! typed, a password among them, from the window the person is typing in.
//!
//! Focus moves without a press only to the process that holds it now, to the
//! desktop shell, to the one process the shell granted it to for a person
//! open (focus_grant.rs), or to a process the holder started moments ago (a
//! tool the terminal runs). Parties are named by thread group, so a second
//! thread of the holder counts as the holder.

use super::focus_grant::{Asker, Grants};

/// How long after it starts a child of the holder may take focus as it opens.
pub const SPAWN_GRACE_MS: u64 = 5_000;

/// Who holds focus, by thread group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    /// Nothing has held focus since the window manager started: the first
    /// window opens focused.
    Never,
    /// Nothing holds it now; this group held it last (None when that process
    /// is gone). Minimising every window does not open focus to anyone.
    Was(Option<u32>),
    /// This group holds it.
    Is(u32),
}

/// Whether `asker` may take focus while `holder` holds it, with `shell` the
/// the thread group of desktop shell. Time is the asker read of the kernel
/// process table (`asker.now_ms`), the clock its start time is on. A grant
/// that matches is used up.
pub fn may_take(holder: Holder, shell: Option<u32>, asker: &Asker, grants: &mut Grants) -> bool {
    let Some(group) = asker.group else { return false };
    let holder = match holder {
        Holder::Never => return true,
        Holder::Was(last) => last,
        Holder::Is(g) => Some(g),
    };
    if Some(group) == holder || Some(group) == shell {
        return true;
    }
    let Some(now_ms) = asker.now_ms else { return false };
    if grants.take(asker, now_ms) {
        return true;
    }
    let fresh = asker.started_ms.is_some_and(|s| now_ms.saturating_sub(s) <= SPAWN_GRACE_MS);
    fresh && holder.is_some() && asker.parent_group == holder
}

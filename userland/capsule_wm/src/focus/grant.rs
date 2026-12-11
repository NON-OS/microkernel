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

/// Whether `asker` may take focus at `now_ms` while `holder` (the focused
/// window owner thread group, None when nothing is focused or its owner
/// is gone) holds it, with `shell` the thread group of the desktop shell. A grant
/// that matches is used up.
pub fn may_take(
    holder: Option<u32>,
    shell: Option<u32>,
    asker: &Asker,
    grants: &mut Grants,
    now_ms: u64,
) -> bool {
    let Some(group) = asker.group else { return false };
    let Some(holder) = holder else { return true };
    if group == holder || Some(group) == shell {
        return true;
    }
    if grants.take(asker, now_ms) {
        return true;
    }
    let fresh = asker.started_ms.is_some_and(|s| now_ms.saturating_sub(s) <= SPAWN_GRACE_MS);
    fresh && asker.parent_group == Some(holder)
}

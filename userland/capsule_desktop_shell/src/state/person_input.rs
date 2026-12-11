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

//! When a person last pressed a key, a button or the screen, as the input
//! router delivered it to the shell. The shell grants an app focus
//! (wm_client::focus_grant) only just after one, so no open the shell makes
//! on its own timer, or for the request of another process, moves the keys.

use core::sync::atomic::{AtomicI64, Ordering};

/// How long after a person press an open still counts as theirs.
pub const PERSON_MS: i64 = 1_000;

/// Never pressed.
const NEVER: i64 = i64::MIN;

static LAST: AtomicI64 = AtomicI64::new(NEVER);

/// The press of a person, at `now_ms`.
pub fn pressed(now_ms: i64) {
    LAST.store(now_ms, Ordering::Relaxed);
}

/// Whether a press came within PERSON_MS before `now_ms`.
pub fn recent(now_ms: i64) -> bool {
    recent_after(LAST.load(Ordering::Relaxed), now_ms)
}

/// Whether a press at `last` is within PERSON_MS before `now_ms`.
pub fn recent_after(last: i64, now_ms: i64) -> bool {
    last != NEVER && (0..=PERSON_MS).contains(&now_ms.saturating_sub(last))
}

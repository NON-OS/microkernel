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

use super::Context;
use crate::state::{CursorState, GrabTable, KeyTargets, SubscriptionTable};

const BLANK: nonos_libc::InputEvent = nonos_libc::InputEvent {
    kind: 0,
    flags: 0,
    code: 0,
    x: 0,
    y: 0,
    delta_x: 0,
    delta_y: 0,
    timestamp_ns: 0,
};

impl Context {
    pub const fn new() -> Self {
        Self {
            subscriptions: SubscriptionTable::new(),
            grabs: GrabTable::new(),
            key_targets: KeyTargets::new(),
            press: None,
            hover: None,
            hover_tick: 0,
            hover_owed: None,
            cursor: CursorState::new(),
            compositor_port: 0,
            wm_port: 0,
            policy_port: 0,
            policy: crate::state::policy_turn::PolicyTurn::new(),
            display_checked_ms: 0,
            shell_pid: 0,
            last_focus_pid: 0,
            held_keys: crate::state::focus_hold::Held::new(BLANK),
            wm_notices: 0,
            wm_watch_ms: 0,
            last_input: 0,
            next_request_id: 1,
            delivered_count: 0,
            dropped_count: 0,
            keys_given_up: 0,
            keys_told: 0,
            cursor_x: 0,
            cursor_y: 0,
            cursor_dirty: false,
            trusted: None,
            bond: crate::route::bond::Bond { told_ms: None, refused: None },
            idle: crate::state::Idle::new(0),
            session_locked: false,
            unlocked_ms: None,
            auto_lock: crate::state::idle::AutoLock::new(),
            session_shown: [None; crate::route::session_lock::MAX_SHOWN],
        }
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

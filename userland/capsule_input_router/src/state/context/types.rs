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

use crate::state::{CursorState, GrabTable, Hover, KeyTargets, Press, SubscriptionTable};

pub struct Context {
    pub subscriptions: SubscriptionTable,
    pub grabs: GrabTable,
    pub key_targets: KeyTargets,
    pub press: Option<Press>,
    pub hover: Option<Hover>,
    pub hover_tick: u32,
    /// A motion the hover count skipped, asked about when the input stops.
    pub hover_owed: Option<(nonos_libc::InputEvent, u32, u32)>,
    pub cursor: CursorState,
    pub compositor_port: u32,
    pub wm_port: u32,
    pub policy_port: u32,
    /// When the policy store's settings are read next (policy_turn.rs).
    pub policy: crate::state::policy_turn::PolicyTurn,
    pub display_checked_ms: i64,
    pub shell_pid: u32,
    pub last_focus_pid: u32,
    /// Keys typed while the focus was not known (state/focus_hold.rs).
    pub held_keys: crate::state::focus_hold::Held<nonos_libc::InputEvent>,
    /// The window manager whose focus notices the router follows, 0 before
    /// it subscribed, and when it asks next whether that is still the one.
    pub wm_notices: u32,
    pub wm_watch_ms: u64,
    /// The pid the router last delivered a key-down or a press to, 0 when
    /// the last one reached nobody (route/recent.rs).
    pub last_input: u32,
    pub next_request_id: u32,
    pub delivered_count: u64,
    pub dropped_count: u64,
    /// Held keys given up, past the hold or its room (route/focus_hold.rs),
    /// and how many of them the shell has been told of.
    pub keys_given_up: u32,
    pub keys_told: u32,
    pub cursor_x: u32,
    pub cursor_y: u32,
    pub cursor_dirty: bool,
    /// The trusted band's hold as the compositor last told it.
    pub trusted: Option<crate::route::trusted_hold::Hold>,
    /// Unauthenticated Bluetooth devices refused on the secure path.
    pub bond: crate::route::bond::Bond,
    /// The time since the last input, and the screen blank it leads to.
    pub idle: crate::state::Idle,
    /// The shell's lock screen is up: every event goes to the shell
    /// (route/session_lock.rs).
    pub session_locked: bool,
    /// The millisecond the shell last unlocked: an event dated at or before
    /// it was posted while locked and goes to the shell as one posted then
    /// (route/session_lock.rs posted_locked).
    pub unlocked_ms: Option<u64>,
    /// When idle time asks the shell to lock (state/idle/auto_lock.rs).
    pub auto_lock: crate::state::idle::AutoLock,
    /// Where the pointer is drawn while locked.
    pub session_shown: crate::route::session_lock::Shown,
}

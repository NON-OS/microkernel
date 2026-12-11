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
//! The shell grants an app focus at the window manager only just after a
//! person press (capsule_desktop_shell state/person_input.rs), and only
//! right before it wakes or starts that app.

use super::person_input::{recent_after, PERSON_MS};

const FRAME: &str = include_str!("../../../capsule_desktop_shell/src/server/input/frame.rs");
const GRANT: &str = include_str!("../../../capsule_desktop_shell/src/wm_client/focus_grant.rs");
const FOCUS: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launcher_request/focus.rs");
const OUTCOME: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launcher_request/outcome.rs");

#[test]
fn a_press_counts_for_a_second_and_never_before_it() {
    assert!(!recent_after(i64::MIN, 0), "never pressed");
    assert!(recent_after(5_000, 5_000));
    assert!(recent_after(5_000, 5_000 + PERSON_MS));
    assert!(!recent_after(5_000, 5_001 + PERSON_MS), "too long ago");
    assert!(!recent_after(5_000, 4_999), "a press after now");
}

#[test]
fn presses_are_stamped_only_past_the_lock_and_the_attention_screen() {
    let lock = FRAME.find("crate::server::lock::filter").expect("the lock filter");
    let attention = FRAME.find("attention::filter").expect("the attention filter");
    let stamp = FRAME.find("person_input::pressed").expect("the stamp");
    assert!(lock < stamp && attention < stamp);
    assert!(FRAME.contains("INPUT_KIND_KEY_DOWN | INPUT_KIND_BUTTON_DOWN | INPUT_KIND_TOUCH"));
}

#[test]
fn a_grant_is_sent_only_after_a_press_and_before_the_wake_or_the_start() {
    assert!(GRANT.contains("if !person_input::recent(mk_uptime_ms()) {\n        return false;"));
    let grant = FOCUS.find("grant_running(pid)").expect("granted before the focus frame");
    assert!(grant < FOCUS.find("mk_ipc_send_to_pid(pid").expect("the focus frame"));
    let grant = OUTCOME.find("grant_starting(service)").expect("granted before the spawn");
    assert!(grant < OUTCOME.find("mk_spawn_instance(service)").expect("the spawn"));
}

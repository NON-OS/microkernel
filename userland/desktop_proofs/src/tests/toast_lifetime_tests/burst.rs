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

//! A burst of notices is put up, not painted, one by one: the loop shows
//! the panel once the inbox is drained, so it is drawn once for the burst
//! (runner/drain.rs). While toasts are owed it only looks at the inbox, and
//! a stream of messages that never pauses holds them back a frame at most.

use crate::shell_tick::{toasts_owed, wait_ms, TOAST_OWED_MS};

const NOTIFY: &str =
    include_str!("../../../../capsule_desktop_shell/src/server/handlers/notify.rs");
const DRAIN: &str = include_str!("../../../../capsule_desktop_shell/src/server/runner/drain.rs");

#[test]
fn toasts_owed_wait_a_frame_at_most() {
    assert_eq!(TOAST_OWED_MS, 16, "a frame at 60 Hz");
    assert!(!toasts_owed(100, 100));
    assert!(!toasts_owed(115, 100));
    assert!(toasts_owed(116, 100));
    assert!(!toasts_owed(99, 100), "a clock behind owes nothing yet");
    assert!(toasts_owed(i64::MAX, 0));
    assert_eq!(wait_ms(100, 2000, 1), 1, "owed: the inbox is looked at, not waited on");
}

#[test]
fn a_notice_is_put_up_and_the_loop_paints_the_burst_once() {
    assert!(!NOTIFY.contains("paint_chrome"), "the handler paints no chrome of its own");
    assert!(!NOTIFY.contains("sync_toast_layer"), "nor shows the panel itself");
    assert!(NOTIFY.contains("ctx.toasts.push("));
    assert!(DRAIN.contains("toasts_owed(now"), "the drain goes back to show what is owed");
    assert!(DRAIN.contains("(true, _) => 1"), "and only looks at the inbox meanwhile");
}

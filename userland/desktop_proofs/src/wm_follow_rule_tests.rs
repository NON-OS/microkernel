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
//! The shell subscribes to the notices of the window manager again once the
//! registry names another window manager than the one it subscribed to: one
//! that init started again knows no subscriber.

use crate::shell_wm_follow_rule::lost;

#[test]
fn a_window_manager_started_again_loses_the_subscription() {
    assert!(lost(41, 77), "the registry names another process");
}

#[test]
fn the_same_window_manager_keeps_it() {
    assert!(!lost(41, 41));
}

#[test]
fn none_known_on_either_side_asks_nothing() {
    assert!(!lost(0, 77), "no subscription is held yet: the tick subscribes anyway");
    assert!(!lost(41, 0), "the window manager is between its end and its start");
}

#[test]
fn the_tick_follows_and_each_subscription_remembers_its_window_manager() {
    let shell =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_desktop_shell/src");
    let tick = std::fs::read_to_string(shell.join("server/runner/on_tick.rs")).unwrap();
    let follow = tick.find("crate::server::wm_follow::follow(ctx);").expect("the tick follows");
    assert!(follow < tick.find("if !ctx.links.wm_notify_ready").unwrap(), "before it subscribes");
    for f in ["setup/prime/run/subscribe_wm.rs", "server/retry_wm_subscription.rs"] {
        let text = std::fs::read_to_string(shell.join(f)).unwrap();
        assert!(
            text.contains("ctx.links.wm_subscribed_pid = crate::server::wm_follow::registered();"),
            "{f}"
        );
    }
}

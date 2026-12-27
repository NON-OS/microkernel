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
//! The shell makes its input subscription, its grab and its overlays again
//! with an input router or compositor that init started again, and holds the
//! new compositor only once the overlays are registered with it.

use crate::shell_peer_follow::peer_follow_rule::{
    compositor_step, held_after, input_lost, Compositor,
};

const TICK: &str = include_str!("../../capsule_desktop_shell/src/server/runner/on_tick.rs");
const FOLLOW: &str = include_str!("../../capsule_desktop_shell/src/server/peer_follow.rs");
const PRIME: &str =
    include_str!("../../capsule_desktop_shell/src/setup/prime/run/subscribe_input.rs");
const RETRY: &str =
    include_str!("../../capsule_desktop_shell/src/server/retry_input_subscription.rs");

#[test]
fn a_router_started_again_drops_the_subscription() {
    assert!(input_lost(true, 41, 77));
    assert!(!input_lost(true, 41, 41), "the same router keeps it");
    assert!(!input_lost(false, 41, 77), "none held: the tick subscribes anyway");
    assert!(!input_lost(true, 41, 0), "the router is between its end and its start");
}

#[test]
fn a_compositor_started_again_gets_the_overlays_again() {
    assert_eq!(compositor_step(41, 77), Compositor::Remake);
    assert_eq!(compositor_step(41, 41), Compositor::Keep);
    assert_eq!(compositor_step(41, 0), Compositor::Keep, "between its end and its start");
    assert_eq!(compositor_step(0, 77), Compositor::Adopt, "none named at start");
}

#[test]
fn the_new_compositor_is_held_only_once_registered() {
    assert_eq!(held_after(41, 77, true), 77);
    assert_eq!(held_after(41, 77, false), 41, "a failed attempt is made again");
    let mut held = 41;
    for made in [false, false, true] {
        held = held_after(held, 77, made);
        if compositor_step(held, 77) == Compositor::Keep {
            break;
        }
    }
    assert_eq!(held, 77);
}

#[test]
fn the_tick_follows_before_it_subscribes_and_subscriptions_record_the_router() {
    let input = TICK.find("crate::server::peer_follow::follow_input(ctx);").expect("input");
    assert!(input < TICK.find("if !ctx.links.input_ready").unwrap());
    let comp =
        TICK.find("crate::server::peer_follow::follow_compositor(ctx);").expect("compositor");
    assert!(comp < TICK.find("crate::server::canvas::follow(ctx);").unwrap());
    for (f, text) in [("subscribe_input.rs", PRIME), ("retry_input_subscription.rs", RETRY)] {
        let pid = text.find("input_router_pid()").unwrap_or_else(|| panic!("{f}: pid first"));
        let held = text.find("ctx.links.input_subscribed_pid = pid;").expect(f);
        assert!(pid < held, "{f}");
    }
    let lost = FOLLOW.find("ctx.links.input_ready = false;").unwrap();
    assert!(FOLLOW[lost..].contains("ctx.links.grab_held = Default::default();"));
    let again = FOLLOW.find("let made = super::canvas::again(ctx).is_ok();").unwrap();
    assert!(again < FOLLOW.find("held_after(ctx.links.compositor_pid, pid, made)").unwrap());
}

#[test]
fn a_window_manager_started_again_is_asked_at_its_new_port() {
    let wm = include_str!("../../capsule_desktop_shell/src/server/wm_follow.rs");
    let lost = wm.find("ctx.links.wm_notify_ready = false;").expect("lost");
    assert!(wm[lost..].contains("ctx.ports.wm_port = port;"));
}

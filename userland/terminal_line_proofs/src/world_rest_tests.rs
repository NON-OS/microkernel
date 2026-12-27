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

//! The street rests while another window is in front of the Terminal, so
//! the window a person opens over it draws at once, and wakes when the
//! Terminal comes back (capsule_terminal world/rest_rule.rs), on the order
//! the Terminal runs a tick in (world/tick.rs) and hears focus in
//! (term/terminal/app_impl.rs).

use crate::world_rest::{said, shades};

const TICK: &str = include_str!("../../capsule_terminal/src/world/tick.rs");
const APP: &str = include_str!("../../capsule_terminal/src/term/terminal/app_impl.rs");

/// A model of the ticks of the world over a few seconds: the window behind
/// another for some of them. What counts is how many ticks shade the street.
fn shaded(ticks: &[(bool, bool)]) -> usize {
    ticks.iter().filter(|&&(focused, door)| shades(true, focused, door)).count()
}

#[test]
fn the_street_is_shaded_while_the_terminal_is_in_front() {
    assert!(shades(true, true, false));
    assert_eq!(shaded(&[(true, false); 100]), 100);
}

#[test]
fn the_street_rests_while_another_window_is_in_front() {
    assert!(!shades(true, false, false));
    assert_eq!(shaded(&[(false, false); 100]), 0, "an app opened over it has the processor");
}

#[test]
fn a_step_through_the_door_ends_behind_another_window() {
    assert!(shades(true, false, true));
}

#[test]
fn with_the_shell_in_front_the_street_is_never_shaded() {
    for (focused, door) in [(true, false), (false, false), (true, true), (false, true)] {
        assert!(!shades(false, focused, door));
    }
}

#[test]
fn resting_and_waking_each_say_why() {
    let (rest, wake) = (said(false), said(true));
    assert_ne!(rest, wake);
    for l in [rest, wake] {
        assert!(l.starts_with("[WORLD] ") && l.ends_with('\n'), "{l}");
    }
    assert!(rest.contains("another window is in front"));
    assert!(wake.contains("Terminal is in front"));
}

#[test]
fn a_tick_asks_the_rule_before_it_steps_or_shades() {
    let body = &TICK[TICK.find("pub fn tick(").expect("tick")..];
    let rule = body
        .find("rest_rule::shades(self.on, self.focused, self.door.is_some())")
        .expect("the rule");
    let door = body.find("self.door_tick(now_ms)").expect("the door");
    let frame = body.find("scene.frame(").expect("the frame");
    assert!(rule < door && door < frame);
    assert!(APP.contains(
        "fn focus_changed(&mut self, focused: bool) {\n        self.world.focus(focused"
    ));
}

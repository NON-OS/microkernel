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

//! A touchscreen finger whose lift report is lost is let go once no frame
//! has come for SILENT_MS, and not a tick sooner; one that keeps reporting
//! stays down; a lift that comes late posts no second release; and a pad
//! reset lets a held finger go with the rest.

use nonos_libc::{take_events, INPUT_KIND_BUTTON_UP};

use super::digitizers::*;
use super::driven::bound;
use super::fixture::of_kind;
use super::multitouch_tests::mt;
use crate::hid::{Multitouch, ScreenEvent};
use crate::input::{release_held, screen_tick};

const MAX: (i32, i32) = (4000, 3000);

/// The silence a held finger is let go after (SILENT_MS in screen.rs).
const SILENT_MS: u64 = 300;

fn touch(m: &mut Multitouch, down: bool) -> [Option<ScreenEvent>; 2] {
    let r = report(&[at(down, 7, 2000, 1500), at(false, 0, 0, 0)], 1, false);
    let f = m.frame(&r).expect("a frame");
    m.screen.step(&f, MAX)
}

#[test]
fn a_finger_unheard_is_let_go_at_the_silence_and_not_before() {
    let mut m = mt(SCREEN, 2);
    assert!(matches!(touch(&mut m, true)[0], Some(ScreenEvent::Press(..))));
    assert_eq!(m.screen.tick(1000), None, "the tick that hears the frame");
    for now in (1001..1000 + SILENT_MS).step_by(16) {
        assert_eq!(m.screen.tick(now), None, "let go at {now}");
    }
    assert_eq!(m.screen.tick(1000 + SILENT_MS - 1), None);
    assert_eq!(m.screen.tick(1000 + SILENT_MS), Some(ScreenEvent::Release));
    assert_eq!(m.screen.tick(1000 + 10 * SILENT_MS), None, "let go twice");
}

#[test]
fn a_finger_that_keeps_reporting_stays_down_and_a_late_lift_posts_nothing() {
    let mut m = mt(SCREEN, 2);
    touch(&mut m, true);
    for now in (0..5000).step_by(10) {
        assert_eq!(m.screen.tick(now), None, "let go at {now}");
        assert!(matches!(touch(&mut m, true), [Some(ScreenEvent::Move(..)), None]));
    }
    m.screen.tick(5000);
    assert_eq!(m.screen.tick(5000 + SILENT_MS), Some(ScreenEvent::Release));
    assert_eq!(touch(&mut m, false), [None, None], "the late lift");
    assert!(matches!(touch(&mut m, true)[0], Some(ScreenEvent::Press(..))), "a new touch");
}

#[test]
fn nothing_held_is_nothing_let_go() {
    let mut m = mt(SCREEN, 2);
    assert_eq!(m.screen.tick(0), None);
    assert_eq!(m.screen.tick(100 * SILENT_MS), None);
    assert_eq!(m.screen.let_go(), None);
}

#[test]
fn the_serving_pass_and_a_reset_post_the_release() {
    let (_rig, mut state) = bound();
    state.mt = mt(SCREEN, 2);
    touch(&mut state.mt, true);
    screen_tick(&mut state, 0);
    screen_tick(&mut state, SILENT_MS);
    let ups = of_kind(&take_events(), INPUT_KIND_BUTTON_UP);
    assert_eq!(ups.iter().map(|e| e.code).collect::<Vec<_>>(), vec![1], "the pass let it go");
    touch(&mut state.mt, true);
    release_held(&mut state);
    let ups = of_kind(&take_events(), INPUT_KIND_BUTTON_UP);
    assert_eq!(ups.iter().map(|e| e.code).collect::<Vec<_>>(), vec![1], "the reset let it go");
    release_held(&mut state);
    assert!(of_kind(&take_events(), INPUT_KIND_BUTTON_UP).is_empty(), "nothing held");
}

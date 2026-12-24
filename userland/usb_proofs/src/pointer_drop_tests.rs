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

//! USB pointer input is never dropped unsaid: a mouse or tablet report the
//! kernel's input queue refuses is counted where GET_STATE reads it, the run
//! of them said when it begins and, once SETTLE reports in a row have gone
//! through, said with how many were lost. Each pointer has its own run.

use nonos_libc::{refuse_posts, reset, take_debug, take_posted};

use crate::hid::drop_run::SETTLE;
use crate::hid::mouse_event::MouseEvent;
use crate::hid::post_failures::pointer_post_failures;
use crate::hid::tablet::TabletReport;
use crate::hid::{Mouse, Tablet};

const STEP: MouseEvent = MouseEvent { dx: 3, dy: -1, dz: 0, buttons: 0 };

#[test]
fn mouse_reports_the_queue_refuses_are_counted_and_said() {
    reset();
    let mut m = Mouse::new();
    let counted = pointer_post_failures();
    refuse_posts(3);
    (0..3).for_each(|_| m.apply(STEP));
    assert!(take_posted().is_empty(), "nothing went through");
    // The count is the driver's, shared by every test thread: at least ours.
    assert!(pointer_post_failures() >= counted + 3);
    let said = take_debug();
    assert_eq!(said.len(), 1, "one line for the run: {said:?}");
    assert!(said[0].contains("pointer input is being dropped"), "{said:?}");

    (0..SETTLE).for_each(|_| m.apply(STEP));
    assert_eq!(take_posted().len() as u64, SETTLE);
    let said = take_debug();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("pointer input gets through again"), "{said:?}");
    assert!(said[0].contains("3 reports were dropped ("), "{said:?}");
}

#[test]
fn tablet_reports_the_queue_refuses_are_said_too() {
    reset();
    let mut t = Tablet::new();
    let at = TabletReport { buttons: 0, x: 100, y: 200, wheel: 0, at: true };
    refuse_posts(1);
    t.apply(at);
    assert!(take_debug()[0].contains("pointer input is being dropped"));
    (0..SETTLE).for_each(|_| t.apply(at));
    let said = take_debug();
    assert!(said.len() == 1 && said[0].contains("1 reports were dropped ("), "{said:?}");
}

#[test]
fn each_pointer_has_its_own_run() {
    reset();
    let (mut a, mut b) = (Mouse::new(), Mouse::new());
    refuse_posts(1);
    a.apply(STEP);
    assert_eq!(take_debug().len(), 1);
    // The other mouse getting through does not end the first one's run.
    (0..2 * SETTLE).for_each(|_| b.apply(STEP));
    assert!(take_debug().is_empty());
    (0..SETTLE).for_each(|_| a.apply(STEP));
    assert_eq!(take_debug().len(), 1);
}

#[test]
fn a_pointer_with_room_says_nothing_about_drops() {
    reset();
    let mut m = Mouse::new();
    (0..5000).for_each(|_| m.apply(STEP));
    assert_eq!(take_posted().len(), 5000);
    assert!(take_debug().is_empty());
}

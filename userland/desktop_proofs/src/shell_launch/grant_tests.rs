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
//! The shell grants an app focus at the window manager only while it handles
//! the press of a person, once per press (capsule_desktop_shell
//! state/person_input.rs): no grant outside a press, none after it ends, a
//! second open in the same press gets none, and no request from another
//! process (open-with, the launch of a Terminal) can find a press armed. The
//! token is per process, so one test alone drives it.

use super::person_input::{press_begins, press_ends, take};

const FRAME: &str = include_str!("../../../capsule_desktop_shell/src/server/input/frame.rs");
const GRANT: &str = include_str!("../../../capsule_desktop_shell/src/wm_client/focus_grant.rs");
const LAUNCH: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/launch.rs");

#[test]
fn a_press_grants_once_and_only_while_it_is_handled() {
    assert!(!take(), "no press, no grant: an open-with or launch from a process");
    press_begins();
    assert!(take(), "the open the press caused");
    assert!(!take(), "a second open in the same press");
    press_ends();
    press_begins();
    press_ends();
    assert!(!take(), "a press that opened nothing leaves nothing for later");
    for _ in 0..1_000 {
        assert!(!take(), "repeated requests between presses never find one");
    }
}

#[test]
fn the_press_is_armed_only_around_its_own_handling_and_spent_by_the_grant() {
    let begins = FRAME.find("person_input::press_begins()").expect("armed in the frame");
    let routed = FRAME.find("let done = route(ctx, by, buf, kind);").expect("handled");
    let ends = FRAME.find("person_input::press_ends();").expect("disarmed");
    assert!(FRAME.find("crate::server::lock::filter").expect("lock") < begins);
    assert!(FRAME.find("attention::filter").expect("attention") < begins);
    assert!(begins < routed && routed < ends);
    assert!(GRANT.contains("if !person_input::take() {\n        return false;"));
    assert!(!LAUNCH.contains("person_input"), "a Terminal's request arms nothing");
}

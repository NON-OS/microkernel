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

//! `[APP] <title>: window raised` is said by the app once the window manager
//! has given its window the keys, so a key typed after the line lands in it.
//! The shell's raise only sends the app its focus frame; the app restores and
//! raises its window and asks for the keys in one handling, and the drain says
//! the line only when that ask was taken. The shell says nothing as it sends
//! (tests/log_line_tests/line.rs).

const CONTROL: &str = include_str!("../../../../app_skeleton/src/runner/control.rs");
const DRAIN: &str = include_str!("../../../../app_skeleton/src/runner/inbox/drain.rs");
const APPLY: &str = include_str!("../../../../app_skeleton/src/runner/apply_drain.rs");

#[test]
fn the_window_is_raised_and_then_asks_for_the_keys() {
    let raise = CONTROL.find("wm::window_raise(").expect("raised");
    let keys = CONTROL
        .find("let keys = wm::window_focus(wm_port, next(request_id), window_id).is_ok();")
        .expect("the answer of the focus kept");
    assert!(raise < keys);
    assert!(CONTROL.contains("ControlOutcome::FocusSelf { keys }"));
}

#[test]
fn the_raise_is_said_only_when_the_keys_were_given() {
    assert!(DRAIN.contains("out.raised |= keys;"));
    let when = APPLY.find("if result.raised {").expect("asked");
    let said = APPLY.find("let _ = say(&raised(booted.manifest.title));").expect("said");
    assert!(when < said);
}

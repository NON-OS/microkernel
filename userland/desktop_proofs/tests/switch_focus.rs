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

//! The app window Super and an arrow move: the one the window manager last
//! said has focus, and none once it says the shell or no window has it, or
//! that window closes (capsule_desktop_shell state/ctx/switch/order.rs).

use desktop_proofs::shell_switch::{SwitchOrder, Win};

const A: Win = (10, 1);
const B: Win = (11, 1);

#[test]
fn the_window_focused_last_holds_focus() {
    let mut o = SwitchOrder::default();
    assert_eq!(o.focus(), None, "none before the window manager says");
    o.opened(A);
    assert_eq!(o.focus(), None, "an open window is not focused until it is said to be");
    o.focused(A);
    o.focused(B);
    assert_eq!(o.focus(), Some(B));
}

#[test]
fn focus_on_the_shell_or_no_window_moves_no_app_window() {
    let mut o = SwitchOrder::default();
    o.focused(A);
    o.focus_left();
    assert_eq!(o.focus(), None);
    o.focused(A);
    assert_eq!(o.focus(), Some(A), "back on the window");
}

#[test]
fn the_focused_window_closed_leaves_none_focused() {
    let mut o = SwitchOrder::default();
    o.focused(A);
    o.focused(B);
    o.closed(A);
    assert_eq!(o.focus(), Some(B), "another window closed changes nothing");
    o.closed(B);
    assert_eq!(o.focus(), None);
    o.opened(A);
    assert_eq!(o.focus(), None);
}

#[test]
fn the_shell_tells_the_order_when_focus_leaves_the_apps() {
    let note = include_str!("../../capsule_desktop_shell/src/server/wm_notify_switch.rs");
    let at = note.find("owner_pid == 0 || owner_pid == mk_getpid()").expect("the shell's own");
    assert!(note[at..].contains("ctx.switch.focus_left()"));
}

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
//! With no dock the Terminal opens once at login: not under the lock screen
//! or its prompt, not before the window manager's notices, not while the
//! live-session offer is up or still being asked, and never a second time.
//! Pinned too: the shell's tick asks for it, and the brand brings it forward.

use crate::live_prompt::LivePrompt;
use crate::login_terminal::LoginTerminal;

#[test]
fn nothing_opens_while_the_desktop_is_not_clear() {
    let mut t = LoginTerminal::new();
    assert!(!t.due(false, LivePrompt::Done, false), "locked, prompted or no notices yet");
    assert!(t.due(true, LivePrompt::Done, false), "then once it is clear");
}

#[test]
fn nothing_opens_while_the_live_offer_is_asked_or_up() {
    let mut t = LoginTerminal::new();
    assert!(!t.due(true, LivePrompt::new(), false), "the policy store not answered yet");
    assert!(!t.due(true, LivePrompt::Showing, false), "the offer is up");
    assert!(t.due(true, LivePrompt::Done, false), "answered, dismissed or installed");
}

#[test]
fn it_opens_once_and_never_again() {
    let mut t = LoginTerminal::new();
    assert!(t.due(true, LivePrompt::Done, false));
    assert!(!t.due(true, LivePrompt::Done, false), "a closed Terminal is not reopened");
}

#[test]
fn nothing_comes_in_front_of_a_window_that_is_open() {
    let mut t = LoginTerminal::new();
    assert!(!t.due(true, LivePrompt::new(), true), "at work while the store is asked");
    assert!(!t.due(true, LivePrompt::Done, true), "the store gave up two minutes later");
    assert!(!t.due(true, LivePrompt::Done, false), "nor once that window is closed");
}

const REACH: &str = include_str!("../../../capsule_desktop_shell/src/server/terminal_reach.rs");
const TICK: &str = include_str!("../../../capsule_desktop_shell/src/server/runner/on_tick.rs");
const OFF: &str = include_str!("../../../capsule_desktop_shell/src/server/dock_hooks/off.rs");

#[test]
fn the_tick_asks_and_the_brand_brings_it_the_way_ctrl_alt_t_does() {
    assert!(TICK.contains("crate::server::terminal_reach::at_login(ctx);"));
    assert!(OFF.contains("crate::server::terminal_reach::brand_press(ctx, px, py)"));
    let clear =
        "!ctx.lock.screen.covers() && ctx.lock.choose.is_none() && ctx.links.wm_notify_ready";
    assert!(REACH.contains(clear), "in, with nothing over the desktop");
    assert!(REACH.contains("let at_work = ctx.taskbar.open.contains(&true);"));
    assert_eq!(REACH.matches("super::handlers::escape_chord::bring_terminal(ctx);").count(), 2);
}

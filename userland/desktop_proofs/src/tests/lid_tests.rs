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

//! The lid keys in the shell: each is a system key, closing asks for the
//! screen dark under the one choice there is, and every compositor hears
//! what the lid asks exactly once, a restarted one again. Closing the lid,
//! and opening it after it was shut, says the screen is off and the
//! computer keeps running. The lid changes no window: the compositor only
//! darkens and redraws, and keeps its canvas.

use nonos_app_skeleton::{KEY_LID_CLOSED, KEY_LID_OPENED};

use crate::router_shell_keys::{KEY_LID_CLOSED as ROUTER_CLOSED, KEY_LID_OPENED as ROUTER_OPENED};
use crate::shell_system_keys::lid::{dark, says_stayed_on, LidTold, OnClose, ON_CLOSE, STAYED_ON};
use crate::shell_system_keys::system_key::{system_key, SystemKey};
use crate::toast_state::toast::TOAST_TEXT_MAX;

#[test]
fn the_lid_keys_are_system_keys_with_the_routers_codes() {
    assert_eq!((KEY_LID_CLOSED, KEY_LID_OPENED), (ROUTER_CLOSED, ROUTER_OPENED));
    assert_eq!(system_key(KEY_LID_CLOSED), Some(SystemKey::Lid(true)));
    assert_eq!(system_key(KEY_LID_OPENED), Some(SystemKey::Lid(false)));
}

#[test]
fn closing_blanks_and_nothing_more_until_the_owner_chooses() {
    assert_eq!(ON_CLOSE, OnClose::Blank);
    assert!(dark(true, ON_CLOSE));
    assert!(!dark(false, ON_CLOSE));
}

#[test]
fn a_machine_with_no_lid_is_never_told_one() {
    assert_eq!(LidTold::default().due(9), None);
}

#[test]
fn each_compositor_hears_the_lid_once() {
    let mut lid = LidTold::default();
    assert!(lid.heard(true, ON_CLOSE));
    assert_eq!(lid.due(9), Some(true));
    // No answer: asked again on the next tick.
    assert_eq!(lid.due(9), Some(true));
    lid.told(true, 9);
    assert_eq!(lid.due(9), None);
    // The first reading posted again, or a repeat: nothing new to say.
    lid.heard(true, ON_CLOSE);
    assert_eq!(lid.due(9), None);
    // A restarted compositor came up lit; it is told the lid is shut.
    assert_eq!(lid.due(12), Some(true));
    lid.told(true, 12);
    assert!(!lid.heard(false, ON_CLOSE));
    assert_eq!(lid.due(12), Some(false));
    lid.told(false, 12);
    assert_eq!(lid.due(12), None);
}

#[test]
fn closing_and_opening_a_shut_lid_say_the_screen_is_off() {
    let said = core::str::from_utf8(STAYED_ON);
    assert_eq!(said, Ok("Lid closed: screen off, computer still running"));
    assert!(STAYED_ON.len() <= TOAST_TEXT_MAX, "cut in a toast");
    assert!(says_stayed_on(Some(false), true), "closed");
    assert!(says_stayed_on(None, true), "read closed at boot");
    assert!(says_stayed_on(Some(true), false), "opened after it was shut");
    // A lid read open at boot, or read again as it was.
    assert!(!says_stayed_on(None, false));
    assert!(!says_stayed_on(Some(false), false));
    assert!(!says_stayed_on(Some(true), true));
}

/// Closed and opened, no window moves: the compositor's lid darkens and
/// damages the whole canvas and nothing more, and the shell's lid key
/// tells it and says the words, never asking for a new canvas.
#[test]
fn the_lid_leaves_every_window_where_it_was() {
    let comp = include_str!("../../../compositor/src/server/handlers/lid.rs");
    let body = &comp[comp.find("pub fn handle").expect("handler")..];
    for gone in ["ctx.width =", "ctx.height =", "ctx.plan", "scene", "layers", "heads"] {
        assert!(!body.contains(gone), "the lid touches {gone}");
    }
    assert!(body.contains("ctx.damage.mark_full(ctx.width, ctx.height);"));
    let shell = include_str!("../../../capsule_desktop_shell/src/server/handlers/lid.rs");
    for gone in ["reshape", "canvas", "window"] {
        assert!(!shell.contains(gone), "the shell's lid key touches {gone}");
    }
}

#[test]
fn the_lid_keeps_its_last_reading() {
    let mut lid = LidTold::default();
    assert_eq!(lid.closed(), None);
    lid.heard(true, ON_CLOSE);
    assert_eq!(lid.closed(), Some(true));
    lid.heard(false, ON_CLOSE);
    assert_eq!(lid.closed(), Some(false));
}

#[test]
fn the_shell_reads_the_lid_before_it_hears_the_key() {
    let src = include_str!("../../../capsule_desktop_shell/src/server/handlers/lid.rs");
    let before = src.find("let before = ctx.readings.lid.closed();").expect("read first");
    let heard = src.find("ctx.readings.lid.heard(closed, ON_CLOSE);").expect("heard");
    let says = src.find("if says_stayed_on(before, closed)").expect("asked");
    let toast = src.find("ctx.toasts.replace(STAYED_ON,").expect("said");
    assert!(before < heard && heard < says && says < toast);
}

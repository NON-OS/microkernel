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

//! The boot splash holds the keyboard while it covers the screen; setup, the
//! installer or the desktop asking for the keyboard once its scene is placed
//! takes it from the splash (state/grabs/take_over.rs). Nothing else is
//! taken from, and nothing else takes from the splash.

use crate::router_desk::*;
use crate::state::grabs::stall::STALL_MS;
use nonos_libc::INPUT_KIND_KEY_DOWN;

const SPLASH: u32 = 30;
const SETUP: u32 = 31;
const OTHER: u32 = 32;
const KEYS: u32 = 0b11;

#[test]
fn setups_first_ask_takes_the_keyboard_and_the_next_key_is_setups() {
    let mut ctx = desk(800, 600);
    assert!(ctx.grabs.request(SPLASH, KEYS));
    assert!(ctx.grabs.request_taking(SETUP, KEYS, Some(SPLASH), true));
    key_down(&mut ctx, u32::from(b'a'), 0);
    assert_eq!(of_kind(&sent(), INPUT_KIND_KEY_DOWN), [(SETUP, u32::from(b'a'))]);
    assert!(!ctx.grabs.request(SPLASH, KEYS), "the splash's next ask is refused: it steps aside");
}

#[test]
fn the_splash_letting_go_or_dying_leaves_setups_grab() {
    let mut ctx = desk(800, 600);
    assert!(ctx.grabs.request(SPLASH, KEYS));
    assert!(ctx.grabs.request_taking(SETUP, KEYS, Some(SPLASH), true));
    ctx.grabs.release(SPLASH);
    nonos_libc::kill(SPLASH);
    ctx.forget_pid(SPLASH);
    ctx.purge_dead();
    assert_eq!(ctx.grabs.holder_for(INPUT_KIND_KEY_DOWN), Some(SETUP));
}

#[test]
fn only_the_splash_is_displaced_and_only_by_a_taker() {
    let mut ctx = desk(800, 600);
    assert!(ctx.grabs.request(OTHER, KEYS), "the shell's menu, say");
    assert!(!ctx.grabs.request_taking(SETUP, KEYS, Some(SPLASH), true), "not the splash's");
    assert_eq!(ctx.grabs.holder_for(INPUT_KIND_KEY_DOWN), Some(OTHER));
    let mut ctx = desk(800, 600);
    assert!(ctx.grabs.request(SPLASH, KEYS));
    assert!(!ctx.grabs.request_taking(OTHER, KEYS, Some(SPLASH), false), "no taker");
    assert!(!ctx.grabs.request_taking(SETUP, KEYS, None, true), "no splash running");
    assert_eq!(ctx.grabs.holder_for(INPUT_KIND_KEY_DOWN), Some(SPLASH));
    // An ask for the clicks alone is given, and leaves the keyboard alone.
    assert!(ctx.grabs.request_taking(SETUP, 1 << 2, Some(SPLASH), true));
    assert_eq!(ctx.grabs.holder_for(INPUT_KIND_KEY_DOWN), Some(SPLASH));
}

#[test]
fn a_splash_stalled_past_its_bound_is_let_go_by_the_stall_rule_not_the_take_over() {
    // The two rules stay apart: the take-over needs a taker's ask.
    let mut ctx = desk(800, 600);
    assert!(ctx.grabs.request(SPLASH, KEYS));
    nonos_libc::advance_ms(STALL_MS * 3);
    assert_eq!(ctx.grabs.holder_for(INPUT_KIND_KEY_DOWN), Some(SPLASH));
}

#[test]
fn the_splash_and_the_takers_are_named_grabbers() {
    use crate::route::grab_rule::{GRABBERS, SPLASH, TAKERS};
    assert!(GRABBERS.contains(&SPLASH));
    assert!(TAKERS.iter().all(|t| GRABBERS.contains(t) && *t != SPLASH));
}

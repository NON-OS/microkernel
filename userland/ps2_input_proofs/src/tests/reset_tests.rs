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

//! A keyboard that resets with keys held, as one unplugged and plugged back
//! in does: its self-test pass, 0xAA, lets go of every key held, each with
//! the code it went down with, and the modifiers with them, so no key is
//! stuck down and the next key types plain. Scan set 1's 0xAA is also the
//! break of Left Shift: with Left Shift held it is that, and only that.

use nonos_libc::{take_events, INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};

use super::controller::{Keyboard, MouseKind};
use super::serving::{deliver, serving, A_MAKE};

const SELF_TEST_PASSED: u8 = 0xAA;
const LCTRL_MAKE: u8 = 0x1D;
const LSHIFT_MAKE: u8 = 0x2A;
const E0: u8 = 0xE0;

fn keys(bytes: &[u8]) -> Vec<(u8, bool)> {
    bytes.iter().map(|&b| (b, false)).collect()
}

#[test]
fn a_keyboard_that_resets_lets_go_of_every_key_held() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Absent);
    deliver(&ctl, &mut ctx, &keys(&[LCTRL_MAKE, A_MAKE]));
    let down: Vec<_> = take_events().iter().map(|e| (e.kind, e.code)).collect();
    assert_eq!(down.len(), 2, "{down:?}");
    deliver(&ctl, &mut ctx, &keys(&[SELF_TEST_PASSED]));
    let mut up: Vec<_> = take_events().iter().map(|e| (e.kind, e.code)).collect();
    up.sort();
    let mut want: Vec<_> = down.iter().map(|&(_, c)| (INPUT_KIND_KEY_UP, c)).collect();
    want.sort();
    assert_eq!(up, want, "each key up with the code it went down with");
    deliver(&ctl, &mut ctx, &keys(&[A_MAKE]));
    let next = take_events();
    assert_eq!(next.len(), 1);
    assert_eq!((next[0].kind, next[0].code), (INPUT_KIND_KEY_DOWN, u32::from(b'a')));
    assert_eq!(next[0].flags, 0, "no modifier left held: the next key types plain");
}

#[test]
fn with_left_shift_held_the_byte_is_its_break_and_nothing_else() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Absent);
    deliver(&ctl, &mut ctx, &keys(&[LSHIFT_MAKE, A_MAKE]));
    let down = take_events();
    assert_eq!(down.len(), 2);
    deliver(&ctl, &mut ctx, &keys(&[SELF_TEST_PASSED]));
    let up = take_events();
    assert_eq!(up.len(), 1, "only Left Shift: {up:?}");
    assert_eq!((up[0].kind, up[0].code), (INPUT_KIND_KEY_UP, down[0].code));
}

#[test]
fn after_an_e0_prefix_the_byte_is_a_key_not_a_reset() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Absent);
    deliver(&ctl, &mut ctx, &keys(&[A_MAKE]));
    let _ = take_events();
    deliver(&ctl, &mut ctx, &keys(&[E0, SELF_TEST_PASSED]));
    let after = take_events();
    assert!(after.iter().all(|e| e.code != u32::from(b'a')), "the A was let go: {after:?}");
}

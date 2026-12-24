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

//! PS/2 key events the kernel's input queue refuses are never dropped
//! unsaid: counted where OP_GET_STATE reads them, the run said when it
//! begins and, once SETTLE key events in a row have gone through, said with
//! how many were lost. A keyboard reset's releases are counted the same.

use nonos_libc::{refuse_posts, take_debug, take_events, INPUT_KIND_KEY_DOWN};

use super::controller::{Keyboard, MouseKind};
use super::serving::{deliver, serving, A_MAKE};
use crate::mouse::drop_run::SETTLE;

const A_BREAK: u8 = A_MAKE | 0x80;
const LCTRL_MAKE: u8 = 0x1D;
const SELF_TEST_PASSED: u8 = 0xAA;

fn keys(bytes: &[u8]) -> Vec<(u8, bool)> {
    bytes.iter().map(|&b| (b, false)).collect()
}

/// `n` presses of A, each a make and a break, one key event each.
fn taps(n: u64) -> Vec<(u8, bool)> {
    keys(&[A_MAKE, A_BREAK]).into_iter().cycle().take(2 * n as usize).collect()
}

#[test]
fn key_events_the_queue_refuses_are_counted_and_said() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Absent);
    let _ = (take_debug(), take_events());
    refuse_posts(2);
    deliver(&ctl, &mut ctx, &taps(1));
    assert_eq!(ctx.counters.refused, 2);
    let said = take_debug();
    assert_eq!(said.len(), 1, "one line for the run: {said:?}");
    assert!(said[0].contains("key presses are being dropped"), "{said:?}");

    for _ in 0..SETTLE {
        deliver(&ctl, &mut ctx, &taps(1));
    }
    assert_eq!(take_events().len() as u64, 2 * SETTLE);
    let said = take_debug();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("key presses get through again"), "{said:?}");
    assert!(said[0].contains("2 key events were dropped (2 since start)"), "{said:?}");
}

#[test]
fn releases_a_reset_cannot_post_are_counted_and_said_and_let_go() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Absent);
    deliver(&ctl, &mut ctx, &keys(&[LCTRL_MAKE, A_MAKE]));
    let _ = (take_debug(), take_events());
    refuse_posts(2);
    deliver(&ctl, &mut ctx, &keys(&[SELF_TEST_PASSED]));
    assert!(take_events().is_empty(), "no release went through");
    assert_eq!(ctx.counters.refused, 2);
    assert!(take_debug().iter().any(|l| l.contains("key presses are being dropped")));
    // Let go in the driver all the same: the next key types plain.
    deliver(&ctl, &mut ctx, &keys(&[A_MAKE]));
    let next = take_events();
    assert_eq!((next[0].kind, next[0].code), (INPUT_KIND_KEY_DOWN, u32::from(b'a')));
    assert_eq!(next[0].flags, 0);
}

#[test]
fn a_keyboard_with_room_says_nothing_about_drops() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Absent);
    let _ = (take_debug(), take_events());
    for _ in 0..200 {
        deliver(&ctl, &mut ctx, &taps(1));
    }
    assert_eq!(take_events().len(), 400);
    assert_eq!(ctx.counters.refused, 0);
    assert!(take_debug().iter().all(|l| !l.contains("dropped")));
}

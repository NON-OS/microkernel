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

//! Boot keyboard reports that are not plain presses: a usage named twice, a
//! rollover report, a usage the keyboard page names no key, a report of the
//! wrong length and an empty slot.

use crate::keyboard_tests::{report, step, A, B, C};

#[test]
fn a_usage_named_twice_in_one_report_is_pressed_once_and_released_once() {
    let (ev, held, _) = step([0; 6], &report(0, &[A, A, B, A]));
    assert_eq!(ev, vec![(A, true), (B, true)]);
    let (ev, _, _) = step(held, &report(0, &[B]));
    assert_eq!(ev, vec![(A, false)]);
    // All six slots naming one key.
    let (ev, held, _) = step([0; 6], &report(0, &[C; 6]));
    assert_eq!(ev, vec![(C, true)]);
    let (ev, _, _) = step(held, &report(0, &[]));
    assert_eq!(ev, vec![(C, false)]);
}

#[test]
fn a_rollover_report_keeps_the_keys_held_and_makes_no_event() {
    let (_, held, _) = step([0; 6], &report(0, &[A, B]));
    // ErrorRollOver, POSTFail and ErrorUndefined.
    for error in [0x01u8, 0x02, 0x03] {
        // Every slot, as the HID specification has a keyboard send it.
        let (ev, kept, mods) = step(held, &report(0x02, &[error; 6]));
        assert!(ev.is_empty(), "{error:#x} made {ev:?}");
        assert_eq!((kept, mods), (held, Some(0x02)), "{error:#x}");
        // The report after it is read against the keys held before it.
        let (ev, _, _) = step(kept, &report(0, &[A, C]));
        assert_eq!(ev, vec![(C, true), (B, false)], "after {error:#x}");
        // One error slot among usages says the same.
        let (ev, kept, _) = step(held, &report(0, &[A, error, C]));
        assert!(ev.is_empty(), "{error:#x} among keys made {ev:?}");
        assert_eq!(kept, held);
    }
}

#[test]
fn a_usage_the_keyboard_page_names_no_key_makes_no_event() {
    // Reserved usages, and the modifiers, which a boot report carries as
    // bits in its first byte rather than in a key slot; 0xF8 is the Sleep
    // key a media interface comes out as.
    for key in (0xA5u8..=0xAF).chain(0xDE..=0xFF).filter(|&k| k != 0xF8) {
        let (ev, held, _) = step([0; 6], &report(0, &[key, A]));
        assert_eq!(ev, vec![(A, true)], "usage {key:#x}");
        let (ev, _, _) = step(held, &report(0, &[]));
        assert_eq!(ev, vec![(A, false)], "usage {key:#x}");
    }
}

#[test]
fn every_byte_in_a_key_slot_is_a_key_only_when_the_keyboard_page_says_so() {
    for key in 0..=u8::MAX {
        let is_key = matches!(key, 0x04..=0xA4 | 0xB0..=0xDD | 0xF8);
        let (ev, held, _) = step([0; 6], &report(0, &[key]));
        let want = if is_key { vec![(key, true)] } else { vec![] };
        assert_eq!(ev, want, "usage {key:#x} pressed");
        // Whatever a slot held, a report naming nothing lifts only keys.
        let (ev, _, _) = step(held, &report(0, &[]));
        let want = if is_key { vec![(key, false)] } else { vec![] };
        assert_eq!(ev, want, "usage {key:#x} released");
    }
}

#[test]
fn a_report_that_is_not_eight_bytes_changes_nothing() {
    let (_, held, _) = step([0; 6], &report(0x01, &[A, B]));
    for len in (0..8).chain(9..=16) {
        let mut raw = report(0x04, &[C]).to_vec();
        raw.resize(len, 0);
        let (ev, kept, mods) = step(held, &raw);
        assert!(ev.is_empty(), "{len} bytes made {ev:?}");
        // Not even the modifier byte is taken from it.
        assert_eq!((kept, mods), (held, None), "{len} bytes");
    }
}

#[test]
fn an_empty_slot_is_no_key() {
    let (ev, held, _) = step([0; 6], &report(0, &[0, 0, 0, 0, 0, 0]));
    assert!(ev.is_empty());
    assert_eq!(held, [0; 6]);
}

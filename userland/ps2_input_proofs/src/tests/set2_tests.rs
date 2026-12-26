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

//! A controller that hands on the keyboard's set 2 codes untranslated. The
//! bring-up finds it by the keyboard's ID (AB 83 untranslated, AB 41 with
//! translation on), and the driver then reads set 2 as the controller would
//! have translated it: each key below, typed in set 2, posts what the same
//! key typed in set 1 posts. Read as set 1, Enter, Escape, Space and the
//! arrows post nothing and A posts Enter.

use nonos_libc::take_events;

use super::controller::{Keyboard, MouseKind};
use super::serving::{deliver, serving};
use super::shared::machine;
use crate::init::enable_keyboard;
use crate::poll::untranslate::Untranslate;

/// Each key as set 1 and as set 2 send it, a press then a release.
const KEYS: &[(&str, &[u8], &[u8])] = &[
    ("Enter", &[0x1C, 0x9C], &[0x5A, 0xF0, 0x5A]),
    ("Escape", &[0x01, 0x81], &[0x76, 0xF0, 0x76]),
    ("Space", &[0x39, 0xB9], &[0x29, 0xF0, 0x29]),
    ("A", &[0x1E, 0x9E], &[0x1C, 0xF0, 0x1C]),
    ("1", &[0x02, 0x82], &[0x16, 0xF0, 0x16]),
    ("Backspace", &[0x0E, 0x8E], &[0x66, 0xF0, 0x66]),
    ("Up", &[0xE0, 0x48, 0xE0, 0xC8], &[0xE0, 0x75, 0xE0, 0xF0, 0x75]),
    ("Down", &[0xE0, 0x50, 0xE0, 0xD0], &[0xE0, 0x72, 0xE0, 0xF0, 0x72]),
    ("keypad Enter", &[0xE0, 0x1C, 0xE0, 0x9C], &[0xE0, 0x5A, 0xE0, 0xF0, 0x5A]),
    ("Shift+A", &[0x2A, 0x1E, 0x9E, 0xAA], &[0x12, 0x1C, 0xF0, 0x1C, 0xF0, 0x12]),
    ("F7", &[0x41, 0xC1], &[0x83, 0xF0, 0x83]),
    ("F12", &[0x58, 0xD8], &[0x07, 0xF0, 0x07]),
    (
        "Pause",
        &[0xE1, 0x1D, 0x45, 0xE1, 0x9D, 0xC5],
        &[0xE1, 0x14, 0x77, 0xE1, 0xF0, 0x14, 0xF0, 0x77],
    ),
];

fn typed(set2: bool, bytes: &[u8]) -> Vec<(u16, u32)> {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Absent);
    ctx.drainer.untranslate = Untranslate::new(set2);
    let _ = take_events();
    let bytes: Vec<(u8, bool)> = bytes.iter().map(|&b| (b, false)).collect();
    deliver(&ctl, &mut ctx, &bytes);
    take_events().iter().map(|e| (e.kind, e.code)).collect()
}

#[test]
fn a_controller_that_does_not_translate_is_found_by_the_keyboards_id() {
    let (ctl, _port) = machine(Keyboard::MF2, MouseKind::Absent);
    ctl.borrow_mut().never_translates = true;
    assert_eq!(enable_keyboard(7), Ok(true), "AB 83 reached the driver");
    let (_ctl, _port) = machine(Keyboard::MF2, MouseKind::Absent);
    assert_eq!(enable_keyboard(7), Ok(false), "translated: AB 41");
    let (_ctl, _port) = machine(Keyboard::PROMPT, MouseKind::Absent);
    assert_eq!(enable_keyboard(7), Ok(false), "no ID: read as translated, as before");
    let (_ctl, _port) = machine(Keyboard::DEAD, MouseKind::Absent);
    assert_eq!(enable_keyboard(7), Ok(false), "no answer at all");
}

#[test]
fn set_2_codes_post_the_keys_set_1_codes_post() {
    for (name, set1, set2) in KEYS {
        let want = typed(false, set1);
        assert!(!want.is_empty(), "{name}: set 1 posts the key");
        assert_eq!(typed(true, set2), want, "{name}");
    }
}

#[test]
fn set_2_codes_read_as_set_1_lose_the_keys_setup_moves_by() {
    for (name, set1, set2) in
        KEYS.iter().filter(|k| matches!(k.0, "Enter" | "Escape" | "Space" | "Up"))
    {
        assert_ne!(typed(false, set2), typed(false, set1), "{name}");
    }
}

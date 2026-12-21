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

//! The toolbar from the keyboard: every button has a key, the customary one
//! where browsers agree on it, and a key typed into a page or the address
//! bar without Ctrl or Alt stands for no button.

use capsule_browser_proofs::browser::ui::toolbar_geom::Part;
use capsule_browser_proofs::browser::ui::toolbar_key::toolbar_part;
use nonos_app_skeleton::{KEY_F1, KEY_HOME, KEY_LEFT, KEY_RIGHT, MOD_ALT, MOD_CTRL, MOD_SHIFT};

const ALL: [Part; 10] = [
    Part::Back,
    Part::Fwd,
    Part::Reload,
    Part::Home,
    Part::Pill,
    Part::Route,
    Part::Reader,
    Part::Star,
    Part::Tabs,
    Part::Sidebar,
];

#[test]
fn the_customary_keys_press_their_buttons() {
    let cases = [
        (KEY_LEFT, MOD_ALT, Part::Back),
        (KEY_RIGHT, MOD_ALT, Part::Fwd),
        (KEY_F1 + 4, 0, Part::Reload),
        (u32::from(b'r'), MOD_CTRL, Part::Reload),
        (u32::from(b'R'), MOD_CTRL, Part::Reload),
        (KEY_HOME, MOD_ALT, Part::Home),
        (u32::from(b'd'), MOD_CTRL, Part::Star),
        (KEY_F1 + 8, 0, Part::Reader),
        (u32::from(b'b'), MOD_CTRL, Part::Sidebar),
        (u32::from(b'A'), MOD_CTRL | MOD_SHIFT, Part::Tabs),
        (u32::from(b','), MOD_CTRL, Part::Route),
    ];
    for (code, flags, want) in cases {
        assert_eq!(toolbar_part(code, flags), Some(want), "{code:#x} {flags:#x}");
    }
}

#[test]
fn every_button_but_the_address_pill_has_a_key() {
    let codes = (0x20..0x7F).chain([KEY_LEFT, KEY_RIGHT, KEY_HOME]).chain(KEY_F1..KEY_F1 + 12);
    let mods = [0, MOD_CTRL, MOD_ALT, MOD_CTRL | MOD_SHIFT];
    let keyed: Vec<Part> = codes.flat_map(|c| mods.map(|m| toolbar_part(c, m))).flatten().collect();
    for part in ALL.into_iter().filter(|&p| p != Part::Pill) {
        assert!(keyed.contains(&part), "{part:?} has no key");
    }
}

#[test]
fn typing_presses_no_button() {
    for code in (0x20..0x7F).chain([KEY_LEFT, KEY_RIGHT, KEY_HOME]) {
        for flags in [0, MOD_SHIFT] {
            assert_eq!(toolbar_part(code, flags), None, "{code:#x} {flags:#x}");
        }
    }
}

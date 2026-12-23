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
//! Stepping into the console and back follows the system's motion setting:
//! A key typed in the terminal's world reaches the shell: the rule over the
//! keys, the letters it leaves the world kept in step with the world's own
//! keys, and its place in the world's key handling, read from the source.

use crate::world_typed::{for_the_shell, WORLD_LETTERS};
use nonos_app_skeleton::{
    KEY_ENTER, KEY_ESC, KEY_F1, KEY_LEFT, KEY_UP, MOD_ALT, MOD_CTRL, MOD_SHIFT,
};

const KEYS: &str = include_str!("../../capsule_terminal/src/world/keys.rs");
const HELD: &str = include_str!("../../capsule_terminal/src/world/held.rs");
const ACT: &str = include_str!("../../capsule_terminal/src/world/act.rs");
const DOOR: &str = include_str!("../../capsule_terminal/src/world/door.rs");
const FRONT: &str = include_str!("../../capsule_terminal/src/term/terminal/front.rs");

#[test]
fn a_command_typed_in_the_world_is_for_the_shell() {
    for c in "lpnxyzqrtuvbcfghijkmo0123456789/.-~|LP".chars() {
        assert!(for_the_shell(c as u32, 0), "{c}");
    }
    assert!(for_the_shell('L' as u32, MOD_SHIFT), "Shift is typing");
}

#[test]
fn the_world_keeps_its_own_keys() {
    for c in "wasdeWASDE".chars() {
        assert!(!for_the_shell(c as u32, 0), "{c} walks or acts");
    }
    for code in [KEY_LEFT, KEY_UP, KEY_ESC, KEY_ENTER, KEY_F1, ' ' as u32, 0x7f] {
        assert!(!for_the_shell(code, 0), "{code:#x}");
    }
    for flags in [MOD_CTRL, MOD_ALT] {
        assert!(!for_the_shell('l' as u32, flags), "a chord, not typing");
    }
    // The letters left to the world are the ones it walks or acts on.
    for c in WORLD_LETTERS {
        let keyed = HELD.contains(&format!("Some('{c}')")) || ACT.contains(&format!("'{c}' |"));
        assert!(keyed, "{c}");
    }
}

#[test]
fn the_shell_is_in_front_before_the_key_reaches_it() {
    let rule = KEYS.find("if down && super::typed::for_the_shell(e.code, e.flags) {");
    let step = KEYS.find("self.step_in_now();");
    let pass = KEYS.find("return None;\n        }\n        match e.kind");
    assert!(matches!((rule, step, pass), (Some(r), Some(s), Some(p)) if r < s && s < p));
    assert!(
        DOOR.contains("(self.on, self.door, self.cells) = (false, None, alloc::vec::Vec::new());")
    );
    let was = FRONT.find("let was_on = self.world.on;");
    let whole = FRONT.find("if was_on {\n            self.world_handoff();");
    let inner = FRONT.find("self.on_event_inner(event)");
    assert!(matches!((was, whole, inner), (Some(a), Some(b), Some(c)) if a < b && b < c));
}

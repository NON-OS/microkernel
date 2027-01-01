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

//! The find bar takes the characters a key types and no key that types
//! none, so a search with a capital or a quote finds its text.

use editor_screen_proofs::editor::event::on_event;
use editor_screen_proofs::editor::state::State;
use nonos_app_skeleton::{InputEvent, InputKind};

const SHIFT: u32 = 0x1003;
const TAB: u32 = 0x09;

fn press(s: &mut State, code: u32) {
    on_event(
        s,
        InputEvent {
            kind: InputKind::KeyDown,
            flags: 0,
            code,
            x: 0,
            y: 0,
            delta_x: 0,
            delta_y: 0,
            timestamp_ns: 0,
        },
    );
}

#[test]
fn a_search_typed_with_shift_finds_its_text() {
    let mut s = State::new();
    assert!(s.type_bytes(b"a % b\n(\"%\", 3)"));
    s.find_active = true;
    for code in [SHIFT, '"' as u32, SHIFT, '%' as u32, 0x1009, SHIFT, '"' as u32] {
        press(&mut s, code);
    }
    assert_eq!(s.find_buf, "\"%\"");
    assert_eq!(s.sel_range(), Some((7, 10)));
}

#[test]
fn the_replacement_takes_no_modifier_key() {
    let mut s = State::new();
    s.find_active = true;
    press(&mut s, TAB);
    for code in [SHIFT, 'É' as u32, SHIFT, '%' as u32] {
        press(&mut s, code);
    }
    assert_eq!(s.replace_buf, "É%");
}

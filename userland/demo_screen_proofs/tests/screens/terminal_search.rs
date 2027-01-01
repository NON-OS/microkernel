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

//! The search bar takes the characters a key types and no key that types
//! none: a search with a capital holds the capital alone.

use demo_screen_proofs::tab_probe::searched;
use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, MOD_CTRL, MOD_SHIFT};

fn press(t: &mut Terminal, flags: u16, code: u32) {
    let kind = InputKind::KeyDown;
    t.on_event(InputEvent {
        kind,
        flags,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    });
}

#[test]
fn a_modifier_key_types_nothing_into_the_search() {
    let _alone = super::frame::alone();
    nonos_libc::show(1920, 1080, "driver.virtio_gpu0");
    let mut t = Terminal::new();
    crate::console::step_in(&mut t);
    press(&mut t, MOD_CTRL | MOD_SHIFT, u32::from('F'));
    assert_eq!(searched(&t), Some(""));
    for (flags, code) in
        [(0, 0x1003), (MOD_SHIFT, u32::from('E')), (0, 0x1009), (0, u32::from('r'))]
    {
        press(&mut t, flags, code);
    }
    assert_eq!(searched(&t), Some("Er"));
}

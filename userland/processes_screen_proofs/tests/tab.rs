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

//! Tab steps the process manager to its next screen, as its key help says,
//! and Alt alone moves nothing: a frame after Tab is the frame after the
//! number key of the next screen.

use nonos_app_skeleton::runner::chrome::learn_display;
use nonos_app_skeleton::{App, InputEvent, InputKind, PaintBuffer, KEY_TAB};
use processes_screen_proofs::pm::ProcessManager;

/* The code the keyboard drivers give the left Alt key (KEYCODE_LALT). */
const LEFT_ALT: u32 = 0x1005;
const W: u32 = 1200;
const H: u32 = 800;

fn frame(keys: &[u32]) -> Vec<u32> {
    learn_display(1920, 1080);
    let mut pm = ProcessManager::new();
    pm.on_tick();
    for &code in keys {
        let (flags, x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0, 0);
        pm.on_event(InputEvent {
            kind: InputKind::KeyDown,
            flags,
            code,
            x,
            y,
            delta_x,
            delta_y,
            timestamp_ns,
        });
    }
    let mut px = vec![0u32; (W * H) as usize];
    pm.paint(&mut PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H });
    px
}

#[test]
fn tab_steps_to_the_next_screen_in_turn() {
    assert!(frame(&[KEY_TAB]) == frame(&[u32::from(b'2')]), "one Tab is the second screen");
    assert!(frame(&[KEY_TAB, KEY_TAB]) == frame(&[u32::from(b'3')]), "two Tabs are the third");
    assert!(frame(&[KEY_TAB]) != frame(&[]), "Tab moves off the first screen");
}

#[test]
fn alt_alone_moves_no_screen() {
    assert!(frame(&[LEFT_ALT]) == frame(&[]), "Alt pressed alone leaves the screen as it was");
}

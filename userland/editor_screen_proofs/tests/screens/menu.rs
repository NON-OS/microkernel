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

//! The File menu, with Save and Keep on a start that keeps what the person
//! asks to keep, and shut, with the reason beside it, on one that keeps
//! nothing, as a live stick does.

use editor_screen_proofs::editor::Editor;
use nonos_app_skeleton::{App, InputEvent, InputKind, PaintBuffer, KEY_F1};
use nonos_libc::scene::{self, Scene};

use crate::golden::check;
use crate::shot::Shot;

const W: u32 = 1280;
const H: u32 = 720;

fn file_menu(keeps: bool) -> Shot {
    scene::set(Scene { keeps, ..Scene::default() });
    let mut editor = Editor::new();
    let mut px = vec![0u32; (W * H) as usize];
    editor.paint(&mut PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H });
    editor.after_first_frame();
    let (x, y, delta_x, delta_y, timestamp_ns, flags) = (0, 0, 0, 0, 0, 0);
    let code = KEY_F1 + 9;
    editor.on_event(InputEvent {
        kind: InputKind::KeyDown,
        flags,
        code,
        x,
        y,
        delta_x,
        delta_y,
        timestamp_ns,
    });
    editor.paint(&mut PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H });
    Shot { w: W, h: H, px }
}

/* One test: whether this start keeps is one setting for the process. */
#[test]
fn save_and_keep_is_in_the_file_menu_and_shut_with_its_reason_when_nothing_is_kept() {
    check("editor_01_file_menu", &file_menu(true));
    check("editor_02_file_menu_shut", &file_menu(false));
}

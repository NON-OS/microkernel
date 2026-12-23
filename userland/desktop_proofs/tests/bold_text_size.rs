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

//! The bold face follows the chosen text size as the regular face does: the
//! focused app's title on the menu bar and the wordmark beside it grow with
//! every other title, on every display scale, and what is measured for them
//! is what is drawn. Its own binary, as it sets the one display scale and
//! text size (`SCALE`).

use desktop_proofs::ui_font::{bold_px, scaled, set_scale, BRAND_PX, MENU_PX};
use nonos_toolkit::font::ttf::{self, text_scale};

static SCALE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn regular(text: &str, px: f32) -> f32 {
    ttf::measure(text, scaled(px), false) as f32
}

fn bold(text: &str, px: f32) -> f32 {
    let face = ttf::builtin_face(false, true).expect("the bold face");
    ttf::measure_with(face, text, bold_px(px)) as f32
}

#[test]
fn the_bold_titles_grow_with_the_text_size_as_the_others_do() {
    let _held = SCALE.lock().unwrap_or_else(|e| e.into_inner());
    for q in [4, 5, 6, 8] {
        set_scale(q);
        text_scale::set_steps(1);
        let (usual_bold, usual_regular) = (bold("Image Viewer", MENU_PX), regular("File", MENU_PX));
        let usual_mark = bold("NØNOS", BRAND_PX);
        // At the usual size the bold face is drawn at the size it always was.
        let face = ttf::builtin_face(false, true).expect("the bold face");
        assert_eq!(
            usual_bold,
            ttf::measure_with(face, "Image Viewer", scaled(MENU_PX)) as f32,
            "q={q}"
        );
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let want = regular("File", MENU_PX) / usual_regular;
            for (got, usual, what) in [
                (bold("Image Viewer", MENU_PX), usual_bold, "title"),
                (bold("NØNOS", BRAND_PX), usual_mark, "wordmark"),
            ] {
                let grew = got / usual;
                assert!(
                    (grew - want).abs() < 0.12,
                    "q={q} text size {steps}: the bold {what} grew {grew:.2}, the others {want:.2}"
                );
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}

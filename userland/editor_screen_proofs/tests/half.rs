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

//! The Editor names a least size that fits a half of every screen from
//! 1366 by 768 up, so it opens on the half beside the Terminal.

use editor_screen_proofs::editor::app::Editor;
use nonos_app_skeleton::runner::chrome::learn_display;
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use nonos_app_skeleton::App;

const SCREENS: [(u32, u32); 5] =
    [(1024, 768), (1366, 768), (1920, 1080), (2560, 1440), (3840, 2160)];

/* One test in a program of its own: the scale is one setting for the process,
 * and the pictures of tests/screens are drawn at another. */
#[test]
fn the_editor_fits_a_half_of_every_screen() {
    let named = Editor::new().min_size().expect("the Editor names its least size");
    for (w, h) in SCREENS {
        for band in [0, 72] {
            learn_display(w, h);
            let least = named_least(named, w, h);
            assert!(takes_half(least, w, h, band), "{w}x{h} band {band}: {least:?}");
        }
    }
}

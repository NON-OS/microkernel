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

//! What a person does with a window, step by step on a desk of wallpaper,
//! a Terminal behind and the dock in front: open it, drag it by its title
//! bar in small steps, make it full screen and back, and close it. The
//! screen is only repainted where each step said, and after every step it
//! is the full frame: no frame shows a window at two places or a stale
//! pixel where it was, so nothing tears.

use super::repaint_rig::{assert_current, open, resized, submit};
use crate::tests::scene::frame_model::{layer, Screen, H, W};
use crate::{damage::DamageAccumulator, scene::SceneTable, scene_remove::remove_by_pid};

const WALLPAPER: u32 = 1;
const TERMINAL: u32 = 2;
const DOCK: u32 = 3;
const APP: u32 = 4;

#[test]
fn open_drag_full_screen_and_close_never_show_a_torn_frame() {
    let (mut scene, mut acc) = (SceneTable::new(), DamageAccumulator::new());
    submit(&mut scene, &mut acc, layer(WALLPAPER, 0, 0, W, H, 1));
    open(&mut scene, &mut acc, TERMINAL, (W / 8, H / 6, W / 2, H / 2));
    submit(&mut scene, &mut acc, layer(DOCK, W / 4, H - 6, W / 2, 6, 3));
    let mut screen = Screen::composed(&scene);
    let mut step = |scene: &SceneTable, acc: &mut DamageAccumulator, what: &str| {
        screen.repaint(scene, acc);
        assert_current(&screen, scene, what);
    };
    let (w, h) = (W / 3, H / 3);
    let (mut x, mut y) = (W / 3, H / 4);
    open(&mut scene, &mut acc, APP, (x, y, w, h));
    step(&scene, &mut acc, "opened");
    // A drag: the window resubmitted one pointer step at a time, right and
    // down, over the Terminal and under the dock, then back up and left.
    for (i, (dx, dy)) in
        core::iter::repeat_n((3i32, 1i32), 40).chain(core::iter::repeat_n((-2, -2), 30)).enumerate()
    {
        x = (x as i32 + dx).clamp(0, (W - w) as i32) as u32;
        y = (y as i32 + dy).clamp(0, (H - h) as i32) as u32;
        submit(&mut scene, &mut acc, layer(APP, x, y, w, h, 2));
        step(&scene, &mut acc, &format!("drag step {i} to {x},{y}"));
    }
    // Full screen: the window on a fresh surface the size of the desk below
    // the menubar, drawn before it shows; then back where the drag left it.
    let menubar = 4;
    submit(&mut scene, &mut acc, resized(APP, 0xF011, (0, menubar, W, H - menubar)));
    step(&scene, &mut acc, "full screen");
    submit(&mut scene, &mut acc, resized(APP, 0xF012, (x, y, w, h)));
    step(&scene, &mut acc, "out of full screen");
    if let Some(r) = remove_by_pid(&mut scene, APP) {
        acc.accumulate(r);
    }
    step(&scene, &mut acc, "closed");
    assert!(scene.layers().all(|l| l.owner_pid != APP), "the window is gone");
}

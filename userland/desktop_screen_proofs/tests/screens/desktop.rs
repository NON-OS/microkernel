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

//! The desktop with its first and its third menubar menu open, with the
//! menu of the desk open, and asking whether to power off, each drawn on
//! the canvas of a 1080p, 1440p and 2160p panel at the scale the shell
//! picks for it.

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::state::Context;

use crate::golden::check;
use crate::shot::Shot;

/// Each canvas and the scale, in quarters, the shell is held to pick for it.
const CANVASES: [(u32, u32, u32); 3] = [(1920, 1080, 5), (2560, 1440, 6), (3840, 2160, 8)];

fn first_menu(c: &mut Context) {
    c.menubar.open = Some(0);
}

fn third_menu(c: &mut Context) {
    c.menubar.open = Some(2);
}

/// The menu of the desk, opened by a right click a third of the way across.
fn desk_menu(c: &mut Context) {
    c.desk_ui.desktop_menu = Some((c.width / 3, c.height / 3));
}

fn power_off(c: &mut Context) {
    c.trusted.power_off.ask();
}

/// A frame name and the state it is drawn in.
type Drawn = (&'static str, fn(&mut Context));

const STATES: [Drawn; 4] = [
    ("desktop_01_first_menu", first_menu),
    ("desktop_02_third_menu", third_menu),
    ("desktop_03_desk_menu", desk_menu),
    ("desktop_04_power_off", power_off),
];

/// The chrome over the desk, as the compositor stacks the two; where both
/// are clear the wallpaper would show, and the frame is black there.
fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

fn shot((w, h, quarters): (u32, u32, u32), state: fn(&mut Context)) -> Shot {
    let set = |c: &mut Context| {
        assert_eq!(c.scale, quarters, "the scale the shell picks for {w}x{h}");
        set_scale(c.scale);
        state(c);
    };
    let (d, ()) = paint_seen(w, h, set, |_| ());
    let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_desktop_menus_and_power_off_match_their_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, state) in STATES {
            check(name, &shot(canvas, state));
        }
    }
}

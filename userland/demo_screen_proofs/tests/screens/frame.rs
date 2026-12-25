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

//! A window framed as app_skeleton's runner frames it (paint_draw.rs): the
//! frame and titlebar at the display's quarters, then the app in the content
//! rectangle, at the size fit_rule opens it at on that display.

use std::sync::{Mutex, MutexGuard, PoisonError};

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::{App, AppManifest, PaintBuffer};
use nonos_toolkit::decorations::{content_rect_at, draw_frame_at, DecorationHit, FrameState};
use nonos_toolkit::design::scale::scale;

/// One test at a time: the scale of the display and the answer slot of a
/// worker belong to the process, as they do in a program, so two tests that
/// draw at once would take each other's.
static ONE: Mutex<()> = Mutex::new(());

pub fn alone() -> MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Shot {
    pub at: AppManifest,
    pub pixels: Vec<u32>,
}

/// Open `app` on a `w` x `h` display and paint one frame of it. The size it
/// asks for is logical and grows by the scale, as fit_display.rs has it.
pub fn shoot<A: App>(app: &mut A, w: u32, h: u32) -> Shot {
    learn_display(w, h);
    let mut asked = app.manifest();
    (asked.width, asked.height) = (scale().px(asked.width), scale().px(asked.height));
    let at = fit_manifest(asked, w, h, foot_band());
    let q = quarters_for(w, h);
    let mut pixels = vec![0u32; (at.width * at.height) as usize];
    let mut fb = PaintBuffer {
        pixels: &mut pixels,
        stride_words: at.width,
        width: at.width,
        height: at.height,
    };
    let state = FrameState { hover: DecorationHit::None, focused: true };
    draw_frame_at(&mut fb, false, at.title, state, 0, q);
    let c = content_rect_at(at.width, at.height, false, q);
    let framed = fb.pixels.to_vec();
    app.paint(&mut fb.sub(c.x, c.y, c.w, c.h));
    // The app owns its content rectangle and nothing else: the frame, its
    // border and its shadow stay as the frame drew them.
    for (i, (now, was)) in pixels.iter().zip(&framed).enumerate() {
        let (x, y) = (i as u32 % at.width, i as u32 / at.width);
        let inside = (c.x..c.x + c.w).contains(&x) && (c.y..c.y + c.h).contains(&y);
        assert!(inside || now == was, "{}: painted outside its content at {x},{y}", w * 10_000 + h);
    }
    Shot { at, pixels }
}

/// The band the window manager keeps at the foot for the shell's dock, at
/// scale 1, as the shell tells it (setup/prime/open_chrome_windows.rs): the
/// dock's, or none with no dock.
#[cfg(feature = "desktop-dock")]
pub fn foot_band() -> u32 {
    demo_screen_proofs::render::layout::FOOT_BAND_LOGICAL
}

#[cfg(not(feature = "desktop-dock"))]
pub fn foot_band() -> u32 {
    0
}

/// A golden's name in the lane it is drawn in. The dock keeps a band at the
/// foot, so a window stands shorter and the rows a picture holds can fall
/// elsewhere in it: such a picture is held to one of its own per lane.
pub fn lane(name: &str) -> String {
    if foot_band() == 0 {
        name.to_owned()
    } else {
        format!("{name}_dock")
    }
}

/// The top of the band at the foot of a `w` by `h` display.
pub fn foot_top(w: u32, h: u32) -> u32 {
    h - nonos_app_skeleton::runner::chrome::band_for(foot_band(), w, h)
}

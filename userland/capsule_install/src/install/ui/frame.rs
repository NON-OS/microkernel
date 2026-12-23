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

//! One frame: the ground, the rail of steps, the title, the screen's own
//! body and the keys. In a window the layout leaves no room for the rail.

use nonos_app_skeleton::PaintBuffer;
use nonos_brand::screen::art::ground;
use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::chrome;
use nonos_brand::screen::layout::window_layout;

use super::{keys, screens, steps, subtitle};
use crate::install::state::{Screen, State};

/// The installer in a window of the desktop.
pub fn paint(state: &State, fb: &mut PaintBuffer) {
    let l = window_layout(fb.width, fb.height);
    let cv = &mut Canvas::new(&mut *fb.pixels, fb.stride_words as usize, l);
    paint_full(state, cv, None);
}

/// The installer as the whole canvas, over `art` when there is one.
pub fn paint_full(state: &State, cv: &mut Canvas, art: Option<&[u32]>) {
    ground(cv.buf, art, false);
    let (names, current) = steps::steps(state);
    chrome::rail(cv, names, current);
    chrome::title(cv, state.title(), subtitle::subtitle(state));
    screen(state, cv);
    let (keys, warning) = keys::keys(state);
    chrome::keys(cv, &keys, warning);
}

fn screen(state: &State, cv: &mut Canvas) {
    match state.screen {
        Screen::Welcome => screens::welcome::paint(state, cv),
        Screen::Proofs => screens::proofs::paint(state, cv),
        Screen::Disks => screens::disks::paint(state, cv),
        Screen::Confirm => screens::confirm::paint(state, cv),
        Screen::Writing | Screen::Verifying => screens::writing::paint(state, cv),
        Screen::Owner => screens::owner::paint(cv),
        Screen::Done => screens::done::paint(state, cv),
        Screen::Failed => screens::failed::paint(state, cv),
    }
}

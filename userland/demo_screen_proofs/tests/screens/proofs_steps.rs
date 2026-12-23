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

//! The Proofs window opened, drawn and driven by the keyboard.

use nonos_app_skeleton::runner::chrome::quarters_for;
use nonos_app_skeleton::{App, InputEvent, InputKind, PaintBuffer};
use nonos_libc::show;

use super::frame::shoot;
use demo_screen_proofs::about::About;

fn key(code: u32) -> InputEvent {
    let (flags, x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0, 0);
    InputEvent { kind: InputKind::KeyDown, flags, code, x, y, delta_x, delta_y, timestamp_ns }
}

/// The content of the app over the whole of `w` by `h`, as an enlarged
/// window has it.
pub fn enlarged(app: &mut About, w: u32, h: u32) -> Vec<u32> {
    nonos_toolkit::design::scale::set_scale(quarters_for(w, h));
    let mut pixels = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut pixels, stride_words: w, width: w, height: h };
    app.paint(&mut fb);
    pixels
}

/// The app after its window opened: drawn once, a tick that sends the
/// question and one that takes the answer.
pub fn opened(w: u32, h: u32) -> About {
    show(w, h, "driver.virtio_gpu0");
    let mut app = About::new();
    shoot(&mut app, w, h);
    app.on_tick();
    app.on_tick();
    app
}

pub fn press(app: &mut About, codes: &[u32]) {
    for &c in codes {
        app.on_event(key(c));
    }
}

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
//! A frame: the moment the slider stands at, from the live tape or from the
//! recording being replayed, drawn through the renderer, and the display
//! over it.

use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Bounds;
use nonos_city::{Frame, Stats};

use super::app::CityApp;
use super::hud::{self, Slider};

pub fn paint(app: &mut CityApp, fb: &mut PaintBuffer) {
    let (w, h, stride) = (fb.width, fb.height, fb.stride_words as usize);
    let now = app.now;
    let (city, at, playhead, bounds, label) = match &mut app.replay {
        Some((r, tl)) => {
            let (first, end) = r.tape.span();
            let b = Bounds { clock: now, first, end };
            let log = r.logs.last().map_or(&[][..], |l| &l[..]);
            tl.playhead.settle(b);
            let playhead = tl.playhead;
            let (city, at) = tl.city(&r.tape, log, b);
            (city, at, playhead, b, "Recording")
        }
        None => {
            let b = app.live_bounds();
            app.timeline.playhead.settle(b);
            let playhead = app.timeline.playhead;
            let (city, at) = app.timeline.city(&app.tape, app.log.bytes(), b);
            (city, at, playhead, b, "This machine")
        }
    };
    if let Some(mut frame) = Frame::new(fb.pixels, stride, w, h) {
        app.renderer.render(city, at, &mut frame);
    }
    let slider = Slider { playhead, bounds, label };
    hud::paint(fb, &app.hud, &Stats::of(city), city, &slider);
}

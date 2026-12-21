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
//! The ink of the duration beside a command block.
//! The pointer on a single image: the wheel zooms at the pointer, a drag
//! pans, and a swipe steps to the next or previous image.

use crate::viewer::load;
use crate::viewer::nav::swipe_delta;
use crate::viewer::state::ViewerState;
use crate::viewer::viewport::{clamp_pan_mode, place_mode, zoom_at};
use nonos_app_skeleton::{EventOutcome, InputEvent};

pub(crate) fn on_wheel(st: &mut ViewerState, event: &InputEvent) -> EventOutcome {
    if st.view_w == 0 {
        return EventOutcome::Idle;
    }
    let Some(img) = st.img.as_ref() else { return EventOutcome::Idle };
    let (iw, ih) = (img.w, img.h);
    let factor = if event.delta_y > 0 { 1.25 } else { 0.8 };
    let window = (st.view_w, st.view_h);
    zoom_at(&mut st.view, st.fit_mode, (iw, ih), window, (event.x, event.y), factor);
    EventOutcome::Repaint
}

pub(crate) fn on_button_up(st: &mut ViewerState, event: &InputEvent) -> EventOutcome {
    st.dragging = false;
    let dx = event.x - st.swipe_start_x;
    let dy = event.y - st.swipe_start_y;
    let pannable = h_pannable(st);
    if let Some(step) = swipe_delta(dx, dy, pannable) {
        load::step(st, step);
        return EventOutcome::Repaint;
    }
    EventOutcome::Idle
}

fn h_pannable(st: &ViewerState) -> bool {
    match st.img.as_ref() {
        Some(img) => {
            place_mode(st.fit_mode, img.w, img.h, st.view_w, st.view_h, &st.view).dw > st.view_w
        }
        None => false,
    }
}

pub(crate) fn on_pointer(st: &mut ViewerState, event: &InputEvent) -> EventOutcome {
    if !st.dragging {
        return EventOutcome::Idle;
    }
    st.view.pan_x += (event.x - st.drag_x) as f32;
    st.view.pan_y += (event.y - st.drag_y) as f32;
    st.drag_x = event.x;
    st.drag_y = event.y;
    if let Some(img) = st.img.as_ref() {
        clamp_pan_mode(&mut st.view, st.fit_mode, img.w, img.h, st.view_w, st.view_h);
    }
    EventOutcome::Repaint
}

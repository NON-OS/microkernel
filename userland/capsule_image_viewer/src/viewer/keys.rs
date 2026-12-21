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
//! The keys on a single image: step, zoom, fit, rotate, flip, the info and
//! help panels, and the slideshow and its pace.

use crate::viewer::load;
use crate::viewer::state::ViewerState;
use crate::viewer::tick::now_ms;
use crate::viewer::viewport::{zoom_at, FitMode};
use nonos_app_skeleton::input::{KEY_LEFT, KEY_RIGHT};
use nonos_app_skeleton::EventOutcome;

fn zoom_center(st: &mut ViewerState, factor: f32) {
    let Some(img) = st.img.as_ref() else { return };
    let (iw, ih) = (img.w, img.h);
    let (cx, cy) = ((st.view_w / 2) as i32, (st.view_h / 2) as i32);
    zoom_at(&mut st.view, st.fit_mode, (iw, ih), (st.view_w, st.view_h), (cx, cy), factor);
}

fn reset_view(st: &mut ViewerState) {
    st.view.zoom = 1.0;
    st.view.pan_x = 0.0;
    st.view.pan_y = 0.0;
}

pub(crate) fn on_key(st: &mut ViewerState, code: u32) -> EventOutcome {
    match code {
        KEY_LEFT => {
            load::step(st, -1);
            return EventOutcome::Repaint;
        }
        KEY_RIGHT => {
            load::step(st, 1);
            return EventOutcome::Repaint;
        }
        _ => {}
    }
    if code > 0x7F {
        return EventOutcome::Idle;
    }
    match code as u8 {
        b'+' | b'=' => zoom_center(st, 1.25),
        b'-' | b'_' => zoom_center(st, 0.8),
        b'0' => reset_view(st),
        b'f' => {
            st.fit_mode = FitMode::Fit;
            reset_view(st);
        }
        b'1' => {
            st.fit_mode = FitMode::Actual;
            reset_view(st);
        }
        b'w' => {
            st.fit_mode = FitMode::Fill;
            reset_view(st);
        }
        b'r' => load::rotate(st),
        b'h' => load::flip_h(st),
        b'v' => load::flip_v(st),
        b'i' => st.info_visible = !st.info_visible,
        b'?' => st.help_visible = !st.help_visible,
        b' ' => {
            if !st.slideshow_on && st.dir.len() <= 1 {
                st.status = alloc::string::String::from("A slideshow needs more than one image");
                return EventOutcome::Repaint;
            }
            st.slideshow_on = !st.slideshow_on;
            st.last_advance_ms = now_ms();
        }
        b'[' => st.interval_ms = st.interval_ms.saturating_sub(500).max(1000),
        b']' => st.interval_ms = (st.interval_ms + 500).min(15000),
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}

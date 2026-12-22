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

//! Any bytes as the body of a request a client sends the compositor, on a
//! canvas of any size: OP_LAYER_CONTENT is held word for word, damage and a
//! submitted layer are clipped to the canvas, every parts block lies inside
//! its box, and every other request is read without a panic.

#![no_main]

use compositor_proofs::requests::area::damage_commit;
use compositor_proofs::requests::content::{layer_content, layer_content_parts};
use compositor_proofs::requests::place::scene_submit;
use compositor_proofs::requests::{capture, place_keyed, pointer, present, remove, toggles, vcp};
use libfuzzer_sys::fuzz_target;

#[path = "compositor_requests_holds.rs"]
mod holds;
use holds::{clipped, content, within, CONTENT_LEN};

fuzz_target!(|data: &[u8]| {
    let (canvas, body) = data.split_at(data.len().min(4));
    let w = u32::from(u16::from_le_bytes([
        *canvas.first().unwrap_or(&0),
        *canvas.get(1).unwrap_or(&0),
    ]));
    let h =
        u32::from(u16::from_le_bytes([*canvas.get(2).unwrap_or(&0), *canvas.get(3).unwrap_or(&0)]));
    content(body);
    let mut padded = body.to_vec();
    padded.resize(CONTENT_LEN, 0);
    content(&padded);
    if let Some(a) = damage_commit(body) {
        clipped(a, w, h);
    }
    if let Some(c) = layer_content(&padded) {
        clipped(c.area, w, h);
    }
    if let Some(p) = scene_submit(body) {
        if let Some(l) = p.layer(1, w, h) {
            assert!(u64::from(l.x) + u64::from(l.width) <= u64::from(w));
            assert!(u64::from(l.y) + u64::from(l.height) <= u64::from(h));
            assert!(l.width != 0 && l.height != 0);
        }
    }
    // Every other request a client sends: read without a panic.
    let _ = capture::screenshot(body);
    let _ = capture::accessibility_get(body);
    let _ = place_keyed::scene_submit_layer(body);
    let _ = place_keyed::scene_remove_layer(body);
    let _ = remove::scene_remove(body);
    let _ = place_keyed::focus_set_window(body);
    let _ = pointer::focus_set(body);
    let _ = pointer::cursor_update(body);
    let _ = pointer::cursor_shape(body);
    let _ = present::present(body);
    let _ = present::present_layer(body);
    if let Some((shown, _, p)) = present::present_layer_parts(body) {
        within(&p, shown.area);
    }
    if let Some((c, p)) = layer_content_parts(body) {
        within(&p, c.area);
    }
    let _ = toggles::lid(body);
    let _ = toggles::idle_blank(body);
    let _ = toggles::frame_trace(body);
    let _ = toggles::brightness_step(body);
    let _ = toggles::output_layout(body);
    let _ = toggles::indicator(body);
    let _ = toggles::night_light(body);
    let _ = toggles::output_scale(body);
    let _ = vcp::set_vcp(body);
});

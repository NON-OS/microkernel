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

//! The buffer of the window drawn with its frame and the ground of the frame,
//! for a pinned buffer to be shown over.

use nonos_toolkit::decorations::frame_bg;

use crate::linux::guest::Guest;

use super::super::super::reshape::Shape;
use super::super::draw::{draw, whole, Drew};
use super::super::frame::redraw::redraw;
use super::plan::Plan;

/// The buffer of the window drawn with its frame and the frame ground
/// where the pixels of the client go: what a pin is shown over.
pub(super) fn ground(guest: &mut Guest, p: Plan) -> bool {
    let scene = &mut guest.scene;
    let (w, h, stride) = p.shape;
    if p.a.framed() {
        let frame = &mut scene.win.frame;
        frame.client_shape = None;
        // Every row a whole stride: what paint.rs reads of those of the client.
        let rows = (stride as usize).checked_mul(h as usize);
        let Some(client) = rows.and_then(|n| frame.client_room(n)) else { return false };
        fill_ground(client, (w, h, stride));
        frame.client_shape = Some(p.shape);
        frame.chrome = None;
        return redraw(scene) == Drew::Shown;
    }
    let all = whole((w, h));
    let drawn = draw(scene, p.bytes, all, |_, out| {
        fill_ground(out, (w, h, stride));
        Some(all)
    });
    drawn == Drew::Shown
}

fn fill_ground(px: &mut [u8], (w, h, stride): Shape) {
    let ground = frame_bg().to_le_bytes();
    for row in px.chunks_mut(stride as usize).take(h as usize) {
        let n = (w as usize * 4).min(row.len());
        for p in row[..n].chunks_exact_mut(4) {
            p.copy_from_slice(&ground);
        }
    }
}

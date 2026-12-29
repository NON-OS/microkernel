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

use nonos_toolkit::decorations::{
    accessory_rect_at, content_rect_at, draw_frame_on, frame_bg, FrameState,
};

use crate::app::{App, AppManifest};
use crate::paint::PaintBuffer;

use super::frame_finish::finish;

/// Draw the whole window, frame and content, into `pixels`.
pub(super) fn draw<A: App>(
    app: &mut A,
    manifest: &AppManifest,
    (stride_words, width, height): (u32, u32, u32),
    pixels: &mut [u32],
    frame: FrameState,
    maximized: bool,
) {
    let mut fb = PaintBuffer { pixels, stride_words, width, height };
    let accessory_w = app.titlebar_accessory_w();
    let q = super::chrome::quarters();
    let ground = app.frame_ground().unwrap_or_else(frame_bg);
    draw_frame_on(&mut fb, maximized, manifest.title, frame, accessory_w, q, ground);
    if let Some(a) = accessory_rect_at(width, height, maximized, accessory_w, q) {
        app.paint_accessory(&mut fb.sub(a.x, a.y, a.w, a.h));
    }
    let c = content_rect_at(width, height, maximized, q);
    app.paint(&mut fb.sub(c.x, c.y, c.w, c.h));
    finish(&mut fb, maximized, frame.focused);
}

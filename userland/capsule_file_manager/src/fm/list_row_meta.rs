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

use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Surface};

use super::entries::Entry;
use super::file_kind::kind_of;
use super::fmt_time::fmt_time;
use super::human_size::human_size;
use nonos_toolkit::font::ttf::line_height;

use super::layout::{font, metrics, px};
use super::list_cols::Cols;
use super::list_kind_label::kind_label;

const META_PX: f32 = 14.0;
const TEXT_DY: u32 = 15;

/// The right-aligned meta cells of the columns shown. Every cell right-aligns
/// on its own column end, the same edge `list_head` set its label against. No row menu
/// is drawn: the capsule has none to open.
pub fn row_meta(fb: &mut impl Surface, entry: &Entry, y: u32, c: &Cols) {
    let meta_px = font(META_PX);
    // Centred in a row the chosen text size has grown, as it is in the usual one.
    let centred = metrics().row_h.saturating_sub(line_height(meta_px).max(0) as u32) / 2;
    let (ty, muted) = ((y + px(TEXT_DY).max(centred)) as i32, roles().muted);
    if c.cols[1].shown() {
        text::right(fb, c.cols[1].x + c.cols[1].w, ty, kind_label(kind_of(entry)), muted, meta_px);
    }
    if let (Some(size), true) = (entry.size, c.cols[2].shown()) {
        text::right(fb, c.cols[2].x + c.cols[2].w, ty, &human_size(size), muted, meta_px);
    }
    if entry.mtime != 0 && c.cols[3].shown() {
        text::right(fb, c.cols[3].x + c.cols[3].w, ty, &fmt_time(entry.mtime), muted, meta_px);
    }
}

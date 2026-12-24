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

use core::sync::atomic::{AtomicU32, Ordering};

use nonos_toolkit::ttf::text_scale::{self, ONE};
use nonos_toolkit::widgets::{text, Checkbox};

use super::layout::{font, px};
use super::state::SortMode;

// The header strip's band, its label em size, the checkbox gutter, and the
// gutter kept clear at the right of the last column.
const HEAD_H: u32 = 30;
pub const HEAD_PX: f32 = 13.0;
const CHECK_COL: u32 = 30;
const END_GUTTER: u32 = 26;
const COL_PAD: u32 = 12;
const GAP: u32 = 8;
const CHECK_PAD: u32 = 8;
/// The narrowest name column kept before a meta column gives way, in logical
/// pixels: a name of about twelve characters at the row's size.
const NAME_MIN: u32 = 120;

/// The header strip's band at the display scale in force, in drawing pixels.
pub fn head_h() -> u32 {
    px(HEAD_H)
}

/// A sortable column: the box it owns, its label, and the sort it selects.
pub struct HeadCol {
    pub x: u32,
    pub w: u32,
    pub mode: SortMode,
    pub label: &'static str,
}

impl HeadCol {
    /// Whether the column is drawn: a meta column the pane has no room for is
    /// laid out with no width, and neither its label nor its cells are drawn.
    pub fn shown(&self) -> bool {
        self.w > 0
    }
}

/// The one column layout for the detail list: `list_head` draws its strip from
/// it, `paint_row` places every cell from it, and `browse_hit` tests against it.
pub struct Cols {
    pub check_x: u32,
    pub tile_x: u32,
    pub tag_end: u32,
    pub cols: [HeadCol; 4],
}

/// A trailing column's width: its header label measured off the free function
/// -- so the hit-test sizes it exactly as the painter did, at the size the
/// toolkit draws it -- padded, then floored at what its values need.
fn col_w(label: &str, min: u32) -> u32 {
    (text::width(label, font(HEAD_PX)) + px(COL_PAD) * 2).max(px(min))
}

/// Width of the check box column: the shared box, which `paint_row` draws at
/// `check_x` and the click tests the whole height of the row against.
pub fn check_w() -> u32 {
    Checkbox::new(false).size().0
}

/// The name column the widest name of the listing needs whole beside its
/// tile, in drawing pixels, as `layout_measure::measure` last found it.
static NAMES: AtomicU32 = AtomicU32::new(0);

/// Keep the name column the widest name of the listing needs: `measure` sets
/// it each paint, before the head, the rows and the hit-test read `cols`.
pub fn keep_names(need: u32) {
    NAMES.store(need, Ordering::Relaxed);
}

/// The narrowest name column kept before a meta column gives way, in drawing
/// pixels. At the usual Text size and below, a name of about twelve
/// characters; above it, room for the widest name of the listing, so Type,
/// Size and Modified give way before a name is cut.
fn name_room() -> u32 {
    let floor = px(NAME_MIN);
    match text_scale::scale() > ONE {
        true => floor.max(NAMES.load(Ordering::Relaxed)),
        false => floor,
    }
}

/// Right-to-left from the content edge, leaving the name column what is left
/// between the filetype tile and the first meta cell. When that would be
/// narrower than `name_room`, Type gives way, then Size, then Modified, so a
/// window the fit rule had to shrink, or a large Text size, still shows names.
pub fn cols(left: u32, cw: u32) -> Cols {
    let (end, gap) = ((left + cw).saturating_sub(px(END_GUTTER)), px(GAP));
    let tile_x = left + px(CHECK_COL);
    let mut w = [col_w("Type", 84), col_w("Size", 92), col_w("Modified", 128)];
    // Each column sits left of the one after it; one with no width takes none.
    let before = |x: u32, w: u32| if w == 0 { x } else { x.saturating_sub(gap + w) };
    let xs = |w: [u32; 3]| {
        let date_x = before(end, w[2]);
        let size_x = before(date_x, w[1]);
        [before(size_x, w[0]), size_x, date_x]
    };
    for drop in 0..3 {
        if xs(w)[0].saturating_sub(gap).saturating_sub(tile_x) >= name_room() {
            break;
        }
        w[drop] = 0;
    }
    let [type_x, size_x, date_x] = xs(w);
    let tag_end = type_x.saturating_sub(gap);
    let name_w = tag_end.saturating_sub(tile_x);
    let cols = [
        HeadCol { x: tile_x, w: name_w, mode: SortMode::Name, label: "Name" },
        HeadCol { x: type_x, w: w[0], mode: SortMode::Type, label: "Type" },
        HeadCol { x: size_x, w: w[1], mode: SortMode::Size, label: "Size" },
        HeadCol { x: date_x, w: w[2], mode: SortMode::Date, label: "Modified" },
    ];
    Cols { check_x: left + px(CHECK_PAD), tile_x, tag_end, cols }
}

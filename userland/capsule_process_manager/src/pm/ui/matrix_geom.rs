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

use alloc::vec::Vec;

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::{line_height, MIN_UI_PX};
use nonos_toolkit::widgets::{Cell, Col, Rect, Table};

use crate::pm::format_caps::CAP_TABLE;

use crate::pm::security::sensitive as sens;

use super::table_geom;
use super::text;

// The ten sensitive authorities, grouped as sensitive.rs groups them. The label
// is the column header, abbreviated because "spawnbroker" at the header's size
// is wider than any column here; auth_legend spells them out. The heads are
// set here, never cut: the code whole at the table's size, or the small size,
// or in two halves at the small size, as the column allows.
pub const MATRIX: [(u64, &[u8]); 10] = [
    (sens::ADMIN, b"ADM"),
    (sens::DEBUG, b"DBG"),
    (sens::DRIVER, b"DRV"),
    (sens::MMIO, b"MMIO"),
    (sens::IRQ, b"IRQ"),
    (sens::DMA, b"DMA"),
    (sens::PIO, b"PIO"),
    (sens::SPAWN_BROKER, b"SPWB"),
    (sens::SPAWN_WINDOW, b"SPWW"),
    (sens::PROC_CTL, b"PCTL"),
];

// In logical pixels: NAME_W is a fixed column the shared table scales, and the
// rest are scaled where they are drawn.
pub const PAD_X: u32 = 14;

pub const NAME_W: u32 = 232;
pub const CELL_DOT: u32 = 12;
// The legend's lines and the room round them, in logical pixels.
pub const LEGEND_LINE_H: u32 = 21;
pub const LEGEND_PAD: u32 = 4;
pub const LEGEND_PAIR_GAP: u32 = 6;
pub const LEGEND_COL_GAP: u32 = 18;

/// The shared table's columns: PROCESS, then one per authority, titled here
/// (`heads`) and not by the table, which would cut a code too wide for it.
pub fn cols() -> Vec<Col<'static>> {
    let names = MATRIX.iter().map(|_| Col::new(""));
    core::iter::once(Col::new("PROCESS").fixed(NAME_W)).chain(names).collect()
}

/// How an authority's code is set in its head: `n` lines of `lines` at `px`.
#[derive(Clone, Copy, Debug)]
pub struct HeadSet {
    pub px: f32,
    pub lines: [&'static [u8]; 2],
    pub n: usize,
}

/// The code whole at `px` if it fits `room`, else its two halves at `px`:
/// never an ellipsis.
pub fn head_set(code: &'static [u8], room: u32, px: f32) -> HeadSet {
    if text::width_of(code, px) <= room {
        return HeadSet { px, lines: [code, b""], n: 1 };
    }
    let (top, bottom) = code.split_at(code.len().div_ceil(2));
    HeadSet { px, lines: [top, bottom], n: 2 }
}

/// Each authority's head in the grid at `grid`, and how its code is set.
/// The room is the head less a hairline each side, so no code touches the
/// next; every head takes one size, the table's where each code fits whole
/// at it, else the small size, so no head stands smaller than its row.
pub fn heads(grid: Rect) -> Vec<(Rect, HeadSet)> {
    let (cols, s) = (cols(), scale());
    let table = Table::new(&cols);
    let room = |cell: Rect| cell.w.saturating_sub(s.hair() * 2);
    let cells: Vec<Rect> = (0..MATRIX.len()).filter_map(|i| table.head_rect(grid, i + 1)).collect();
    let body = s.font(TextRole::Body.px());
    let fits = MATRIX.iter().zip(&cells).all(|((_, c), &h)| text::width_of(c, body) <= room(h));
    let px = if fits { body } else { s.font(MIN_UI_PX) };
    MATRIX.iter().zip(cells).map(|((_, code), h)| (h, head_set(code, room(h), px))).collect()
}

/// The full name format_caps::CAP_TABLE gives an authority.
pub fn full_name(bit: u64) -> &'static [u8] {
    CAP_TABLE.iter().find(|(mask, _)| *mask == bit).map(|(_, name)| *name).unwrap_or(b"")
}

/// The widest legend entry, the code and its spelt-out name, at `px`.
fn entry_w(px: f32) -> u32 {
    (0..MATRIX.len()).map(|i| entry_width(i, px)).max().unwrap_or(0)
}

/// The legend's columns across a pane `pane_w` wide: as many as its widest
/// entry and the gap after it allow, at least one.
pub fn legend_cols(pane_w: u32, px: f32) -> usize {
    let s = scale();
    let room = pane_w.saturating_sub(s.px(PAD_X) * 2) + s.px(LEGEND_COL_GAP);
    let one = entry_w(px) + s.px(LEGEND_COL_GAP);
    ((room / one.max(1)) as usize).clamp(1, MATRIX.len())
}

/// The legend strip's height: its rows of entries and the room round them.
pub fn legend_h(pane_w: u32, px: f32) -> u32 {
    let s = scale();
    let rows = MATRIX.len().div_ceil(legend_cols(pane_w, px)) as u32;
    s.px(LEGEND_PAD) * 2 + rows * s.px(LEGEND_LINE_H)
}

/// The grid's height: the pane less the legend strip under it, which never
/// takes more than half the pane, so the processes stay on screen.
pub fn grid_h(pane_w: u32, pane_h: u32) -> u32 {
    pane_h - legend_h(pane_w, super::metrics::metrics().body_px).min(pane_h / 2)
}

pub fn visible_rows(pane_w: u32, pane_h: u32) -> usize {
    let grid = grid_h(pane_w, pane_h);
    (grid.saturating_sub(table_geom::head_h()) / table_geom::row_h().max(1)) as usize
}

/// How many rows from `first` of `total` the painter hands the grid.
pub fn shown(first: usize, total: usize, pane_w: u32, pane_h: u32) -> usize {
    visible_rows(pane_w, pane_h).min(total.saturating_sub(first))
}

// Pane-local, as the table's hit is. The grid stops above the legend, so the
// strip under it is drawn in the same pane but is never a row.
pub fn hit(table_w: u32, pane_h: u32, first: usize, total: usize, x: i32, y: i32) -> Option<Cell> {
    let rows = (first, shown(first, total, table_w, pane_h));
    table_geom::hit(&cols(), (table_w, grid_h(table_w, pane_h)), rows, x, y)
}

/// Each legend entry's slot in the pane `r`: a column of the legend's width
/// less the gap after it, one line tall, in the order of `MATRIX`, as many
/// as the strip has whole lines for.
pub fn legend_slots(r: Rect, px: f32) -> Vec<Rect> {
    let s = scale();
    let (pad_x, gap, line_h) = (s.px(PAD_X), s.px(LEGEND_COL_GAP), s.px(LEGEND_LINE_H));
    let per_row = legend_cols(r.w, px);
    let col_w = (r.w.saturating_sub(pad_x * 2) + gap) / per_row as u32;
    let y = r.y + grid_h(r.w, r.h) + s.px(LEGEND_PAD);
    let slot = |i: usize| Rect {
        x: r.x + pad_x + (i % per_row) as u32 * col_w,
        y: y + (i / per_row) as u32 * line_h,
        w: col_w.saturating_sub(gap),
        h: line_h,
    };
    (0..MATRIX.len()).map(slot).take_while(|e| e.y + e.h <= r.y + r.h).collect()
}

/// The width a legend entry takes: its code, the gap, its full name.
pub fn entry_width(i: usize, px: f32) -> u32 {
    let (bit, code) = MATRIX[i];
    text::width_of(code, px) + scale().px(LEGEND_PAIR_GAP) + text::width_of(full_name(bit), px)
}

/// The Authority screen as a window `fb_w` by `fb_h` lays it out: its pane,
/// each head and how its code is set, and each legend slot.
pub struct Laid {
    pub pane: Rect,
    pub heads: Vec<(Rect, HeadSet)>,
    pub slots: Vec<Rect>,
    /// The size the legend is drawn at.
    pub legend_px: f32,
}

/// The Authority screen in the pane `pane`, as the painter lays it out.
pub fn laid_in(pane: Rect) -> Laid {
    let grid = Rect { h: grid_h(pane.w, pane.h), ..pane };
    let px = super::metrics::metrics().body_px;
    Laid { pane, heads: heads(grid), slots: legend_slots(pane, px), legend_px: px }
}

/// The top of each of a head's lines, centred down `cell`.
pub fn head_tops(cell: Rect, set: &HeadSet) -> [u32; 2] {
    let lh = line_height(set.px).max(1) as u32;
    let top = cell.y + cell.h.saturating_sub(lh * set.n as u32) / 2;
    [top, top + lh]
}

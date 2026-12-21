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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;

use crate::term::block::{Block, Status};
use crate::term::theme::types::Theme;

#[path = "block_mark.rs"]
mod block_mark;
use block_mark::status_mark;

#[path = "meta_ink.rs"]
mod meta_ink;
use meta_ink::duration_ink;

#[path = "meta_room.rs"]
mod meta_room;
use meta_room::pieces_clear;

/// Size the meta is drawn at. Below the body, because it annotates a command
/// rather than being part of what the command said.
const META_PX: f32 = 11.0;

/// Space between the run marks and the fields they sit beside.
const GAP: u32 = 8;

/// Side of the square the outcome mark is drawn inside, near the cap height of
/// the text it sits beside.
const MARK: u32 = 9;

/// What a command did, at the right hand end of the line that started it.
///
/// Drawn right to left from the edge, so the columns line up down the
/// scrollback whatever each command was called. A reader scanning for the one
/// that failed is looking down a column, not reading each line. `text_end` is
/// where the command's own text stops; nothing is drawn left of it.
pub(super) fn draw_meta(
    fb: &mut PaintBuffer,
    b: &Block,
    stripe: u32,
    y: u32,
    (text_end, max_x): (u32, u32),
    t: &Theme,
) {
    let (top, px) = ((y + scale().hair()) as i32, scale().font(META_PX));
    let ts = core::str::from_utf8(&b.ts).unwrap_or("");
    let (dbuf, dlen) = crate::term::dur::fmt_dur(b.dur_ms);
    let dur = core::str::from_utf8(&dbuf[..dlen]).unwrap_or("");
    let running = b.status == Status::Running;
    let mark = if running { 0 } else { scale().px(MARK) as i32 };
    let widths = [mark, fb.measure_ttf(ts, px), fb.measure_ttf(dur, px)];
    let floor = text_end as i32 + gap();
    let n = pieces_clear(&widths, max_x as i32, gap(), floor);

    let mut right = max_x as i32;
    if n > 0 {
        right = status_mark(fb, b.status, right, top, t);
    }
    if n > 1 && widths[1] > 0 {
        right -= widths[1];
        let _ = fb.text_ttf(right, top, ts, t.dim, px);
        right -= gap();
    }
    if n > 2 {
        let ink = duration_ink(stripe, running, t.dim);
        let _ = fb.text_ttf(right - widths[2], top, dur, ink, px);
    }
}

fn gap() -> i32 {
    scale().px(GAP) as i32
}

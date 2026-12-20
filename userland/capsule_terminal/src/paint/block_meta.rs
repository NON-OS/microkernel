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
/// that failed is looking down a column, not reading each line.
pub(super) fn draw_meta(
    fb: &mut PaintBuffer,
    b: &Block,
    stripe: u32,
    y: u32,
    max_x: u32,
    t: &Theme,
) {
    let (baseline, px) = ((y + scale().hair()) as i32, scale().font(META_PX));
    let mut right = status_mark(fb, b.status, max_x as i32, baseline, t);

    if let Ok(ts) = core::str::from_utf8(&b.ts) {
        right -= fb.measure_ttf(ts, px);
        let _ = fb.text_ttf(right, baseline, ts, t.dim, px);
        right -= gap();
    }

    let (dbuf, dlen) = crate::term::dur::fmt_dur(b.dur_ms);
    if let Ok(dur) = core::str::from_utf8(&dbuf[..dlen]) {
        let x = right - fb.measure_ttf(dur, px);
        let ink = duration_ink(stripe, b.status == Status::Running, t.dim);
        let _ = fb.text_ttf(x, baseline, dur, ink, px);
    }
}

fn gap() -> i32 {
    scale().px(GAP) as i32
}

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

//! FOCUS_SET and CURSOR_UPDATE: who has the keyboard, and where the
//! pointer is drawn.

use super::read::wide;
use super::read::words;
use crate::protocol::{
    CURSOR_SHAPE_REQ_LEN, CURSOR_UPDATE_REQ_LEN, CURSOR_UPDATE_V2_LEN, CURSOR_UPDATE_V3_LEN,
    FOCUS_SET_REQ_LEN,
};

/// FOCUS_SET: the pid now focused; the padding word must be zero.
pub fn focus_set(body: &[u8]) -> Option<u32> {
    let [pid, pad] = words::<2, FOCUS_SET_REQ_LEN>(body)?;
    (pad == 0).then_some(pid)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub x: u32,
    pub y: u32,
    pub visible: bool,
    /// When the input that moved it was posted: the stamp of the kernel in uptime
    /// milliseconds, kept to 32 bits; 0 for none. The frame tracer measures
    /// from it to the frame that shows the move.
    pub posted_ms: u32,
    /// The cycle counter of the router when it took that input from the kernel
    /// ring; 0 for none or a first-version body.
    pub posted_ticks: u64,
    /// The kernel date of the post in nanoseconds on the uptime clock; 0
    /// for none or a body before the third version.
    pub posted_ns: u64,
}

/// CURSOR_UPDATE: any non-zero third word shows the pointer; the fourth is
/// when the input that moved it was posted (0 for none). A second-version
/// body adds the counter stamp of the router after them, a third the kernel
/// date of the post in nanoseconds.
pub fn cursor_update(body: &[u8]) -> Option<Cursor> {
    let wide = |lo: u32, hi: u32| u64::from(lo) | u64::from(hi) << 32;
    let ([x, y, visible, posted_ms], posted_ticks, posted_ns) = match body.len() {
        CURSOR_UPDATE_V3_LEN => {
            let [x, y, v, ms, tl, th, nl, nh] = words::<8, CURSOR_UPDATE_V3_LEN>(body)?;
            ([x, y, v, ms], wide(tl, th), wide(nl, nh))
        }
        CURSOR_UPDATE_V2_LEN => {
            let [x, y, v, ms, tl, th] = words::<6, CURSOR_UPDATE_V2_LEN>(body)?;
            ([x, y, v, ms], wide(tl, th), 0)
        }
        _ => (words::<4, CURSOR_UPDATE_REQ_LEN>(body)?, 0, 0),
    };
    Some(Cursor { x, y, visible: visible != 0, posted_ms, posted_ticks, posted_ns })
}

/// The code that withdraws the say of a surface in the shape: the pointer over it
/// takes the shape of what lies under it again (state/cursor_pick.rs).
pub const CURSOR_WITHDRAW: u32 = 0xFF;

/// The surface a shape is asked for and the shape, which must be one the
/// compositor draws (frame_pacer/cursor_shapes.rs), or None to withdraw.
pub fn cursor_shape(body: &[u8]) -> Option<(u64, Option<u8>)> {
    let [lo, hi, code, pad] = words::<4, CURSOR_SHAPE_REQ_LEN>(body)?;
    let shape = match code {
        CURSOR_WITHDRAW => None,
        c if c <= crate::frame_pacer::cursor_shapes::NESW_CODE as u32 => Some(c as u8),
        _ => return None,
    };
    (pad == 0).then_some((wide(lo, hi), shape))
}

impl Cursor {
    /// Whether the point is on a `w` by `h` canvas.
    pub fn on(&self, w: u32, h: u32) -> bool {
        self.x < w && self.y < h
    }
}

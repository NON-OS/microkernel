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

//! The control frames an app takes from the desktop shell, read and judged.
//! Pure: the runner (control.rs) says whether the sender is the shell.
//!
//! A frame opens with NCTL, version 1 and an op (8 bytes). OP_FOCUS_SELF is
//! those 8 bytes alone. OP_PLACE_SELF carries x, y, width and height after
//! them (u32 little-endian, 24 bytes in all): the window placed to that exact
//! rectangle, for a composed screenshot. It is not behind a feature, because
//! only the desktop shell can have it honoured, as OP_FOCUS_SELF; a frame
//! from anyone else, of a wrong length for its op, or with a zero size or a
//! value past `EDGE_MAX` is dropped without an answer, as control frames are.
//! OP_SNAP_SELF carries one word after them (12 bytes in all): the side of
//! Super and an arrow (snap_rule.rs), the window put on a half of the work
//! area, full screen, or back.

pub const CONTROL_LEN: usize = 8;
pub const PLACE_LEN: usize = CONTROL_LEN + 16;
pub const SNAP_LEN: usize = CONTROL_LEN + 4;
pub const CONTROL_MAGIC: u32 = u32::from_le_bytes(*b"NCTL");
pub const CONTROL_VERSION: u16 = 1;
pub const OP_FOCUS_SELF: u16 = 1;
pub const OP_PLACE_SELF: u16 = 2;
pub const OP_SNAP_SELF: u16 = 3;
/// The largest coordinate or size a placement takes, in pixels.
pub const EDGE_MAX: u32 = 16_384;

/// What a frame asks of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Not a control frame: the app reads it as any other.
    NotControl,
    /// A control frame that asks nothing the app does.
    Dropped,
    FocusSelf,
    /// x, y, width, height.
    PlaceSelf(u32, u32, u32, u32),
    /// The side word of Super and an arrow (snap_rule.rs Side::of).
    SnapSelf(u32),
}

/// What `buf` asks, with `from_shell` saying whether its sender is the
/// desktop shell; asked only of a control frame.
pub fn decide(buf: &[u8], from_shell: impl FnOnce() -> bool) -> Ask {
    let Some(op) = op_of(buf) else { return Ask::NotControl };
    if !from_shell() {
        return Ask::Dropped;
    }
    match (op, buf.len()) {
        (OP_FOCUS_SELF, CONTROL_LEN) => Ask::FocusSelf,
        (OP_PLACE_SELF, PLACE_LEN) => place(&buf[CONTROL_LEN..]),
        (OP_SNAP_SELF, SNAP_LEN) => snap(&buf[CONTROL_LEN..]),
        _ => Ask::Dropped,
    }
}

fn op_of(buf: &[u8]) -> Option<u16> {
    if ![CONTROL_LEN, PLACE_LEN, SNAP_LEN].contains(&buf.len()) {
        return None;
    }
    let magic = u32::from_le_bytes(buf.get(0..4)?.try_into().ok()?);
    let version = u16::from_le_bytes(buf.get(4..6)?.try_into().ok()?);
    let op = u16::from_le_bytes(buf.get(6..8)?.try_into().ok()?);
    (magic == CONTROL_MAGIC && version == CONTROL_VERSION).then_some(op)
}

fn place(body: &[u8]) -> Ask {
    let word =
        |at: usize| body.get(at..at + 4).and_then(|b| b.try_into().ok()).map(u32::from_le_bytes);
    let (Some(x), Some(y), Some(w), Some(h)) = (word(0), word(4), word(8), word(12)) else {
        return Ask::Dropped;
    };
    let fits = [x, y, w, h].iter().all(|v| *v <= EDGE_MAX);
    if w == 0 || h == 0 || !fits {
        return Ask::Dropped;
    }
    Ask::PlaceSelf(x, y, w, h)
}

fn snap(body: &[u8]) -> Ask {
    let word = body.try_into().ok().map(u32::from_le_bytes);
    match word.filter(|w| (1..=4).contains(w)) {
        Some(w) => Ask::SnapSelf(w),
        None => Ask::Dropped,
    }
}

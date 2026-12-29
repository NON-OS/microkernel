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

//! Where Super and an arrow put a window (control_frame.rs OP_SNAP_SELF):
//! the left or right half of the work area, full screen as the green button
//! makes it, and back. Pure: the runner reads the display and moves the
//! window (window_ops/snap.rs).
//!
//! Back undoes the last of them: out of full screen to the rect the window
//! had, then out of a half to the rect it had before the first half. A
//! window moved or resized by hand since it took a half has nothing to go
//! back to, so the key leaves it where the person put it.
//!
//! A half is the window manager's, to the pixel (`halves`, mounted from it):
//! its frame one gap from the edges of the work area and from the other
//! half, as a window opened on a half stands.
//!
//! A title bar dragged to the left or right edge of the display and let go
//! there takes that half, and to the top, under the menubar, full screen
//! (`edge`, drag/press.rs).

pub use super::work_rect::Rect;

#[path = "../../../capsule_wm/src/server/handlers/window_open/halves.rs"]
pub mod halves;

/// The side an arrow names, as the shell sends it: 1 left, 2 right, 3 up
/// (full screen), 4 down (back).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
    Full,
    Back,
}

impl Side {
    /// The side a frame carries; None for any other word.
    pub fn of(word: u32) -> Option<Side> {
        match word {
            1 => Some(Side::Left),
            2 => Some(Side::Right),
            3 => Some(Side::Full),
            4 => Some(Side::Back),
            _ => None,
        }
    }

    /// The word a frame carries for the side.
    pub fn word(self) -> u32 {
        match self {
            Side::Left => 1,
            Side::Right => 2,
            Side::Full => 3,
            Side::Back => 4,
        }
    }
}

/// How near the edge of the display, in pixels, a pointer let go of a title
/// bar puts the window on that side: the pointer stops at the edge, so the
/// band is the edge row and the one beside it.
pub const EDGE_PX: i64 = 2;

/// The side a title bar let go at `pointer` on a `display` puts the window
/// on: the left or right edge a half, the menubar band of height `top` full
/// screen; None anywhere else.
pub fn edge(pointer: (i64, i64), display: (u32, u32), top: u32) -> Option<Side> {
    let (x, y) = pointer;
    if y < i64::from(top) {
        Some(Side::Full)
    } else if x < EDGE_PX {
        Some(Side::Left)
    } else if x >= i64::from(display.0) - EDGE_PX {
        Some(Side::Right)
    } else {
        None
    }
}

/// What the runner does with the window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Snap {
    Stay,
    /// Drawn whole at the rect, out of full screen if it was.
    Place(Rect),
    /// The green button: into full screen, or out of it to its saved rect.
    Toggle,
}

/// The half a window took and the rect it had before it.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct SnapState {
    at: Option<Rect>,
    back: Option<Rect>,
}

/// The left or right half of `work` on a display of `quarters` of scale.
pub fn half(side: Side, work: Rect, quarters: u32) -> Rect {
    let which = match side {
        Side::Right => halves::Half::Right,
        _ => halves::Half::Left,
    };
    halves::half(which, work, quarters)
}

impl SnapState {
    pub const fn new() -> Self {
        Self { at: None, back: None }
    }

    /// The step for `side` of a window at `now`, full screen when
    /// `maximized`, whose rect out of full screen is `saved`, in `work` on a
    /// display of `quarters` of scale, made no smaller than `least`
    /// (min_size.rs). A half narrower or lower than `least` is not taken:
    /// the window stays where it is.
    pub fn step(
        &mut self,
        side: Side,
        now: Rect,
        saved: Rect,
        maximized: bool,
        (work, quarters, least): (Rect, u32, (u32, u32)),
    ) -> Snap {
        let normal = if maximized { saved } else { now };
        match side {
            Side::Left | Side::Right => {
                let to = half(side, work, quarters);
                if to.2 < least.0 || to.3 < least.1 {
                    return Snap::Stay;
                }
                // A new run of halves keeps the rect the window had before it.
                if self.at != Some(normal) {
                    self.back = Some(normal);
                }
                self.at = Some(to);
                match !maximized && to == now {
                    true => Snap::Stay,
                    false => Snap::Place(to),
                }
            }
            Side::Full if maximized => Snap::Stay,
            Side::Full => Snap::Toggle,
            Side::Back if maximized => Snap::Toggle,
            Side::Back => match (self.at, self.back) {
                (Some(at), Some(back)) if at == now => {
                    *self = Self::new();
                    match back == now {
                        true => Snap::Stay,
                        false => Snap::Place(back),
                    }
                }
                _ => Snap::Stay,
            },
        }
    }
}

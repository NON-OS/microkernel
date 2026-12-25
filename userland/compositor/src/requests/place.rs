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

//! SCENE_SUBMIT: a layer placed in a band. SCENE_REMOVE is remove.rs's.

use super::read::{wide, words};
use crate::protocol::SCENE_SUBMIT_REQ_LEN;
use crate::state::scene::{Layer, Watch};

pub use super::remove::scene_remove;

/// SCENE_SUBMIT's body: the surface handle u64, then x, y, width, height
/// and z, u32 each, and a word of flags: `CURTAIN` or nothing.
/// The layer is the lock screen's (state/curtain_rule.rs).
pub const CURTAIN: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub handle: u64,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub z: u32,
    pub curtain: bool,
}

pub fn scene_submit(body: &[u8]) -> Option<Placed> {
    let [lo, hi, x, y, width, height, z, flags] = words::<8, SCENE_SUBMIT_REQ_LEN>(body)?;
    if flags & !CURTAIN != 0 {
        return None;
    }
    let curtain = flags == CURTAIN;
    Some(Placed { handle: wide(lo, hi), x, y, width, height, z, curtain })
}

impl Placed {
    /// The layer for `owner` on a `w` by `h` canvas, or None for an empty
    /// one or one starting off the canvas. A window that runs past the edge
    /// is clipped rather than refused: the WM's display size can differ from
    /// the compositor's by an edge pixel, and a hard reject there left a
    /// window's first submit refused and blank.
    pub fn layer(&self, owner_pid: u32, w: u32, h: u32) -> Option<Layer> {
        let Placed { handle, x, y, width, height, z, curtain } = *self;
        if width == 0 || height == 0 || x >= w || y >= h {
            return None;
        }
        // The size asked for, before the cut: a window far bigger than the
        // screen is told of in its frame (state/scene/watch.rs).
        let watch = Watch { asked: (width, height), ..Watch::default() };
        let (width, height) = (width.min(w - x), height.min(h - y));
        // Stamped by the scene when it is placed, the arrow until its owner asks.
        let (surface_handle, in_use) = (handle, true);
        Some(Layer {
            owner_pid,
            surface_handle,
            x,
            y,
            width,
            height,
            z,
            in_use,
            curtain,
            watch,
            ..Layer::default()
        })
    }
}

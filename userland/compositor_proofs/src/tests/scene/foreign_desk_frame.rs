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

//! The desk driven: a layer submitted with its damage, a frame composed
//! through the compositor's own `compose`, and the pointer moved.

use super::foreign_desk::*;
use super::foreign_kernel::*;
use crate::frame_pacer::compose::{compose, Scene};
use crate::scene::Layer;
use crate::scene_submit::submit_layer;

impl Desk {
    pub(crate) fn submit(&mut self, owner: u32, handle: u64, r: (u32, u32, u32, u32), z: u32) {
        let l = Layer {
            owner_pid: owner,
            surface_handle: handle,
            x: r.0,
            y: r.1,
            width: r.2,
            height: r.3,
            z,
            stack: 0,
            in_use: true,
            window_id: 0,
            keyed: false,
            miss_count: 0,
            cursor: None,
            content: Default::default(),
            opaque: false,
            unread: false,
            curtain: false,
            watch: Default::default(),
        };
        for rect in submit_layer(&mut self.scene, l).expect("room").into_iter().flatten() {
            self.damage.accumulate(rect);
        }
    }

    /// One frame: every damaged rectangle drained and composed.
    pub(crate) fn frame(&mut self) {
        while let Some(r) = self.damage.drain() {
            let dst = self.dst();
            let s = Scene {
                scene: &mut self.scene,
                attach: &mut self.attach,
                kernel: &mut self.kernel,
                damage: &mut self.damage,
                ceiling: u32::MAX,
                wallpaper: None,
            };
            compose(dst, r, s, Some(self.cursor));
        }
    }

    /// The pointer moves, damaging where it was and where it is, as the
    /// cursor-update handler does.
    pub(crate) fn move_cursor(&mut self, x: u32, y: u32) {
        // As cursor_update damages it: the box every shape fits from its hot spot.
        for (cx, cy) in [self.cursor, (x, y)] {
            self.damage.accumulate(crate::state::cursor_pick::reach(cx, cy, W, H));
        }
        self.cursor = (x, y);
    }
}

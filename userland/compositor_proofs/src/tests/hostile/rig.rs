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

//! A canvas, surfaces in host memory and windows placed as the window
//! manager's clients place them: decoded from the asked box, cut to the
//! canvas, submitted by handle.

use crate::attach::AttachCache;
use crate::bench::kernel::MemKernel;
use crate::damage::{DamageAccumulator, Rect};
use crate::frame_pacer::compose::{compose, Scene};
use crate::requests::place::Placed;
use crate::scene::{Layer, SceneTable};
use crate::scene_submit::submit_keyed_layer;
use crate::sw_blitter::Surface;

pub struct Desk {
    pub w: u32,
    pub h: u32,
    pub scene: SceneTable,
    pub attach: AttachCache,
    pub kernel: MemKernel,
    pub canvas: Vec<u32>,
}

impl Desk {
    pub fn new(w: u32, h: u32) -> Desk {
        let (scene, attach, kernel) = (SceneTable::new(), AttachCache::new(), MemKernel::default());
        Desk { w, h, scene, attach, kernel, canvas: vec![0; (w * h) as usize] }
    }

    /// `pid`'s window `id` on surface `handle`, asked at (x, y) `aw` by
    /// `ah`, its surface `sw` by `sh` painted `argb`.
    pub fn window(&mut self, pid: u32, id: u32, at: (u32, u32), ask: (u32, u32), argb: u32) -> u64 {
        let handle = (pid as u64) << 8 | id as u64;
        let (sw, sh) = (ask.0.min(self.w), ask.1.min(self.h));
        self.kernel.register(handle, sw, sh, move |_, _| argb);
        self.place(pid, id, handle, at, ask);
        handle
    }

    pub fn place(&mut self, pid: u32, id: u32, handle: u64, at: (u32, u32), ask: (u32, u32)) {
        let placed =
            Placed { handle, x: at.0, y: at.1, width: ask.0, height: ask.1, z: 1, curtain: false };
        let layer = placed.layer(pid, self.w, self.h).expect("on the canvas");
        let layer = Layer { window_id: id, ..layer };
        submit_keyed_layer(&mut self.scene, layer, None).expect("room");
    }

    pub fn layer(&self, handle: u64) -> Layer {
        *self.scene.layers().find(|l| l.surface_handle == handle).expect("placed")
    }

    pub fn screen(&mut self) -> Surface {
        Surface {
            base_va: self.canvas.as_mut_ptr() as u64,
            stride: self.w * 4,
            width: self.w,
            height: self.h,
            byte_len: self.canvas.len() as u64 * 4,
        }
    }

    /// Compose `rect` of the canvas as a frame does.
    pub fn compose(&mut self, rect: Rect) {
        let dst = self.screen();
        let mut damage = DamageAccumulator::new();
        let s = Scene {
            scene: &mut self.scene,
            attach: &mut self.attach,
            kernel: &mut self.kernel,
            damage: &mut damage,
            ceiling: u32::MAX,
            wallpaper: None,
        };
        compose(dst, rect, s, None);
    }

    pub fn all(&self) -> Rect {
        Rect { x: 0, y: 0, width: self.w, height: self.h }
    }

    pub fn at(&self, x: u32, y: u32) -> u32 {
        self.canvas[(y * self.w + x) as usize]
    }

    /// Look at every window at `now` as the serve loop does each pass.
    pub fn look(&mut self, now: i64, flooding: impl Fn(u32) -> bool) -> Vec<Rect> {
        let mut repaint = Vec::new();
        self.scene.look((self.w, self.h), now, flooding, |r| repaint.push(r));
        repaint
    }
}

/// A binary PPM of `rgb`, to look at a frame by eye.
pub fn ppm(w: u32, h: u32, rgb: &[u8]) -> Vec<u8> {
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    out.extend_from_slice(rgb);
    out
}

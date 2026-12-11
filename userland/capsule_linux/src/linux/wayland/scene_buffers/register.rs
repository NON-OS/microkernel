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

//! The pair registered and shared as one swapchain, and what it says of
//! itself: the handle shown, the frame shown, its shape and what fits.

use nonos_app_skeleton::swap::Swap;

use super::super::reshape::Shape;
use super::super::scene_pixels::Pixels;
use super::types::{Buffers, BUFFERS, EINVAL};

impl Buffers {
    /// `px`, buffer 0 drawn, registered at `shape` and shared with each of
    /// `peers` (the compositor, then the scanout driver if any), as the
    /// the chain of the layer in band `z` with buffer 0 shown. All or none: a buffer
    /// that fails gives back the one before it (and a pair refused is let
    /// go of whole as it drops).
    pub fn register(
        px: [Pixels; BUFFERS],
        shape: Shape,
        peers: (u32, u32),
        z: u32,
        opaque: bool,
    ) -> Result<Buffers, i64> {
        let mut b = Buffers { px, handles: [0; BUFFERS], shape, swap: None, starved: false };
        let mut pairs = [(0u64, 0u64); BUFFERS];
        for (i, pair) in pairs.iter_mut().enumerate() {
            match super::super::present::surface::register(&b.px[i], shape, peers) {
                Ok(p) => (*pair, b.handles[i]) = (p, p.1),
                Err(rc) => return Err(rc),
            }
        }
        let mut swap = Swap::new(&pairs, z).ok_or(EINVAL)?;
        swap.set_opaque(opaque);
        if !swap.adopt(0) {
            return Err(EINVAL);
        }
        b.swap = Some(swap);
        Ok(b)
    }

    /// The handle the layer shows, which names it to the compositor.
    pub fn shown(&self) -> Option<u64> {
        self.swap.as_ref().map(Swap::shown_handle)
    }

    /// The first `bytes` of the buffer shown, which holds the picture.
    pub fn shown_frame(&self, bytes: usize) -> Option<&[u8]> {
        let shown = self.shown()?;
        let j = self.handles.iter().position(|&h| h == shown)?;
        self.px.get(j)?.frame_ref(bytes)
    }

    pub fn handle(&self, i: usize) -> u64 {
        self.handles.get(i).copied().unwrap_or(0)
    }

    /// Whether a frame of `bytes` fits in these buffers.
    pub fn fits(&self, bytes: usize) -> bool {
        self.swap.is_some() && self.px.iter().all(|p| p.span().1 >= bytes as u64)
    }

    pub fn shape(&self) -> Shape {
        self.shape
    }
}

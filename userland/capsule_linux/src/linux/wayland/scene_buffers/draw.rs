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

//! A buffer taken to draw in, brought up to the picture shown except what
//! the caller covers, and its pixels taken out and put back while drawn.

use core::mem;

use nonos_app_skeleton::swap::Stale;

use super::super::scene_pixels::Pixels;
use super::super::swap_copy::{clip, copy, outside, Area};
use super::super::{commit, frame_cost};
use super::types::{Buffers, Patience, ACQUIRE_MS};

impl Buffers {
    /// A buffer to draw in, brought up to the picture shown except `cover`,
    /// which the caller draws whole; None when the compositor released
    /// none in time. A draw that would not wait says nothing of whether
    /// the compositor is releasing buffers, so only one that waited marks
    /// the chain starved.
    pub fn acquire(&mut self, cover: Area, patience: Patience) -> Option<usize> {
        let wait = match patience {
            Patience::Fence if !self.starved => ACQUIRE_MS,
            Patience::Fence | Patience::Now => 0,
        };
        let taken = self.swap.as_mut()?.acquire(wait);
        if patience == Patience::Fence || taken.is_some() {
            self.starved = taken.is_none();
        }
        let (i, stale) = taken?;
        let stale = match stale {
            Stale::None => return Some(i),
            Stale::Box(d) => (d.x, d.y, d.width, d.height),
            Stale::Whole => (0, 0, self.shape.0, self.shape.1),
        };
        if self.bring_up(i, stale, cover) {
            return Some(i);
        }
        self.cancel(i);
        None
    }

    /// The parts of `stale` outside `cover` copied into buffer `i` from the
    /// one shown, which holds the whole picture.
    fn bring_up(&mut self, i: usize, stale: Area, cover: Area) -> bool {
        let Some(shown) = self.shown() else { return false };
        let Some(j) = self.handles.iter().position(|&h| h == shown) else { return false };
        if i == j {
            return true;
        }
        let bytes = self.shape.2 as usize * self.shape.1 as usize;
        let (lo, hi) = self.px.split_at_mut(i.max(j));
        let (to, from) = if i < j { (&mut lo[i], &hi[0]) } else { (&mut hi[0], &lo[j]) };
        let from = from.frame_ref(bytes);
        let (Some(to), Some(from)) = (to.frame(bytes), from) else { return false };
        let (w, h, _) = self.shape;
        outside(stale, cover).into_iter().flatten().all(|a| {
            let (_, _, bw, bh) = clip(a, (w, h)).unwrap_or_default();
            let copied = copy(to, from, self.shape, a);
            if copied {
                commit::launch_clock::laid(frame_cost::box_bytes(bw, bh));
            }
            copied
        })
    }

    /// Buffer `i` pixels, out of the pair while they are drawn.
    pub fn take(&mut self, i: usize) -> Pixels {
        self.px.get_mut(i).map(mem::take).unwrap_or_default()
    }

    pub fn put(&mut self, i: usize, px: Pixels) {
        if let Some(slot) = self.px.get_mut(i) {
            *slot = px;
        }
    }
}

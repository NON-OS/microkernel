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
//! An area of the kept still scene laid afresh (still.rs, still_lay.rs): the
//! ground and every tower over it, in order, through the view moved to it.
//! The whole frame is laid straight into the kept scene, cleared; a part of
//! it into a buffer of the part alone, copied in. A copy of the whole frame
//! held a second G-buffer and owner map the size of the scene, on every new
//! view, beside the kept ones.

use super::super::gbuf::Gbuf;
use super::super::iso::View;
use super::super::tower::Placed;
use super::super::tower_kept::Kept;
use super::{lay_owned, Area, Still};

impl Still {
    /// Lay area `r` of the scene afresh: the ground and every tower over it,
    /// in order, through the view moved to it, with who holds each pixel.
    pub(super) fn recompose(
        &mut self,
        r: Area,
        (w, h): (usize, usize),
        view: &View,
        placed: &[Placed],
        kept: &Kept,
        ground: &impl Fn(&mut Gbuf, &View),
    ) {
        let [x0, y0] = [r[0].max(0), r[1].max(0)];
        let [x1, y1] = [r[2].min(w as i64), r[3].min(h as i64)];
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (pw, ph) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let whole = (pw, ph) == (w, h);
        let kept_g = self.g.take().filter(|g| (g.w, g.h) == (w, h));
        let (mut part, mut owner) = match kept_g {
            Some(mut g) if whole => {
                g.clear();
                let mut owner = core::mem::take(&mut self.owner);
                owner.clear();
                owner.resize(w * h, 0);
                (g, owner)
            }
            g => {
                self.g = g;
                (Gbuf::new(pw, ph), alloc::vec![0u32; pw * ph])
            }
        };
        let at = View { ox: view.ox - x0, oy: view.oy - y0, out: view.out };
        ground(&mut part, &at);
        for (k, (s, foot)) in placed.iter().enumerate() {
            let a = self.towers[k].2;
            if a[2] <= x0 || a[0] >= x1 || a[3] <= y0 || a[1] >= y1 {
                continue;
            }
            if let Some(sp) = kept.sprite(s.id) {
                lay_owned(
                    sp,
                    &mut part,
                    &mut owner,
                    k as u32 + 1,
                    at.at(foot.0, foot.1, 0),
                    self.ticks[k],
                );
            }
        }
        if whole {
            (self.g, self.owner) = (Some(part), owner);
            return;
        }
        let still = self.g.get_or_insert_with(|| Gbuf::new(w, h));
        self.owner.resize(w * h, 0);
        for y in 0..ph {
            let (from, to) = (
                y * pw..(y + 1) * pw,
                (y0 as usize + y) * w + x0 as usize..(y0 as usize + y) * w + x1 as usize,
            );
            still.albedo[to.clone()].copy_from_slice(&part.albedo[from.clone()]);
            still.emit[to.clone()].copy_from_slice(&part.emit[from.clone()]);
            still.depth[to.clone()].copy_from_slice(&part.depth[from.clone()]);
            still.kind[to.clone()].copy_from_slice(&part.kind[from.clone()]);
            still.lift[to.clone()].copy_from_slice(&part.lift[from.clone()]);
            self.owner[to].copy_from_slice(&owner[from]);
        }
    }
}

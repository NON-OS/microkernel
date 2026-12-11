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
//! Laying the kept still scene (still.rs): the whole frame when the view,
//! its size or the towers in it change, else the flicker moved to the tick
//! and the areas of towers whose look changed laid again.

use alloc::vec::Vec;

use super::super::gbuf::Gbuf;
use super::super::iso::View;
use super::super::tower::Placed;
use super::super::tower_kept::{keeps, look, Kept};
use super::super::tower_sprite::TICKS;
use super::{area, lay_owned, repatch, Area, Still};

/// The smallest area holding `a` and `b`.
fn union(a: Area, b: Area) -> Area {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

impl Still {
    /// Lay the still scene into `g`: the ground (`ground`, drawn into a
    /// buffer through a view) and the finished towers `placed`, kept.
    /// False, with `g` untouched, when it cannot.
    pub fn lay(
        &mut self,
        g: &mut Gbuf,
        view: &View,
        placed: &[Placed],
        kept: &mut Kept,
        ground: impl Fn(&mut Gbuf, &View),
    ) -> bool {
        // Every sprite is asked for, so none goes unmarked and swept.
        let ready = placed.iter().fold(!kept.straight, |ok, (s, at)| keeps(s) && kept.ready(view, s, *at) && ok);
        let areas: Option<Vec<Area>> = placed
            .iter()
            .map(|(s, at)| kept.sprite(s.id).map(|sp| area(sp, view.at(at.0, at.1, 0))))
            .collect();
        let (true, Some(areas)) = (ready, areas) else {
            self.view = None;
            return false;
        };
        let ticks: Vec<u8> = placed.iter().map(|(s, _)| (s.state.tick % TICKS) as u8).collect();
        let same = self.view == Some((*view, g.w, g.h))
            && self.towers.len() == placed.len()
            && self.towers.iter().zip(placed).all(|(a, (s, at))| a.0.id == s.id && a.1 == *at);
        let mut redo = Vec::new();
        if same {
            for (k, (s, at)) in placed.iter().enumerate() {
                let l = look(s);
                if self.towers[k].0 != l {
                    redo.push(union(self.towers[k].2, areas[k]));
                    self.towers[k] = (l, *at, areas[k]);
                }
            }
            let still = self.g.as_mut().expect("laid before");
            for (k, (s, at)) in placed.iter().enumerate().filter(|(k, _)| self.ticks[*k] != ticks[*k]) {
                if let Some(sp) = kept.sprite(s.id) {
                    repatch(sp, still, &self.owner, k as u32 + 1, view.at(at.0, at.1, 0), (self.ticks[k], ticks[k]));
                }
            }
        } else {
            self.view = Some((*view, g.w, g.h));
            self.towers = placed.iter().zip(&areas).map(|((s, at), a)| (look(s), *at, *a)).collect();
            redo.push([0, 0, g.w as i64, g.h as i64]);
        }
        self.ticks = ticks;
        for r in redo {
            self.recompose(r, (g.w, g.h), view, placed, kept, &ground);
        }
        let still = self.g.as_ref().expect("laid");
        g.albedo.copy_from_slice(&still.albedo);
        g.emit.copy_from_slice(&still.emit);
        g.depth.copy_from_slice(&still.depth);
        g.kind.copy_from_slice(&still.kind);
        g.lift.copy_from_slice(&still.lift);
        true
    }

    /// Lay area `r` of the scene afresh: the ground and every tower over it,
    /// in order, into a buffer of `r` alone through the view moved to it,
    /// copied into the kept scene with who holds each pixel.
    fn recompose(&mut self, r: Area, (w, h): (usize, usize), view: &View, placed: &[Placed], kept: &Kept, ground: &impl Fn(&mut Gbuf, &View)) {
        let [x0, y0] = [r[0].max(0), r[1].max(0)];
        let [x1, y1] = [r[2].min(w as i64), r[3].min(h as i64)];
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (pw, ph) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let mut part = Gbuf::new(pw, ph);
        let mut owner = alloc::vec![0u32; pw * ph];
        let at = View { ox: view.ox - x0, oy: view.oy - y0, out: view.out };
        ground(&mut part, &at);
        for (k, (s, foot)) in placed.iter().enumerate() {
            let a = self.towers[k].2;
            if a[2] <= x0 || a[0] >= x1 || a[3] <= y0 || a[1] >= y1 {
                continue;
            }
            if let Some(sp) = kept.sprite(s.id) {
                lay_owned(sp, &mut part, &mut owner, k as u32 + 1, at.at(foot.0, foot.1, 0), self.ticks[k]);
            }
        }
        let still = self.g.get_or_insert_with(|| Gbuf::new(w, h));
        if still.w != w || still.h != h {
            *still = Gbuf::new(w, h);
        }
        self.owner.resize(w * h, 0);
        for y in 0..ph {
            let (from, to) = (y * pw..(y + 1) * pw, (y0 as usize + y) * w + x0 as usize..(y0 as usize + y) * w + x1 as usize);
            still.albedo[to.clone()].copy_from_slice(&part.albedo[from.clone()]);
            still.emit[to.clone()].copy_from_slice(&part.emit[from.clone()]);
            still.depth[to.clone()].copy_from_slice(&part.depth[from.clone()]);
            still.kind[to.clone()].copy_from_slice(&part.kind[from.clone()]);
            still.lift[to.clone()].copy_from_slice(&part.lift[from.clone()]);
            self.owner[to].copy_from_slice(&owner[from]);
        }
    }
}

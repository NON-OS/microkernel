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
use super::{area, repatch, Area, Still};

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
        let ready = placed
            .iter()
            .fold(!kept.straight, |ok, (s, at)| keeps(s) && kept.ready(view, s, *at) && ok);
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
        match self.g.as_mut() {
            Some(still) if same => {
                for (k, (s, at)) in placed.iter().enumerate() {
                    let l = look(s);
                    if self.towers[k].0 != l {
                        redo.push(union(self.towers[k].2, areas[k]));
                        self.towers[k] = (l, *at, areas[k]);
                    }
                }
                for (k, (s, at)) in
                    placed.iter().enumerate().filter(|(k, _)| self.ticks[*k] != ticks[*k])
                {
                    if let Some(sp) = kept.sprite(s.id) {
                        repatch(
                            sp,
                            still,
                            &self.owner,
                            k as u32 + 1,
                            view.at(at.0, at.1, 0),
                            (self.ticks[k], ticks[k]),
                        );
                    }
                }
            }
            _ => {
                self.view = Some((*view, g.w, g.h));
                self.towers =
                    placed.iter().zip(&areas).map(|((s, at), a)| (look(s), *at, *a)).collect();
                redo.push([0, 0, g.w as i64, g.h as i64]);
            }
        }
        self.ticks = ticks;
        for r in redo {
            self.recompose(r, (g.w, g.h), view, placed, kept, &ground);
        }
        let Some(still) = self.g.as_ref() else { return false };
        g.albedo.copy_from_slice(&still.albedo);
        g.emit.copy_from_slice(&still.emit);
        g.depth.copy_from_slice(&still.depth);
        g.kind.copy_from_slice(&still.kind);
        g.lift.copy_from_slice(&still.lift);
        true
    }
}
